//! System updates and versions via systemd units (`nakar-update.service`,
//! `nakar-version@N.service`, `nakar-clean.service`) and progress file `/run/nakar/update.json`.
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::CString,
    os::unix::fs::MetadataExt,
    process::Command,
};
use zbus::blocking::{Connection, Proxy};

fn profiles_dir() -> PathBuf {
    if let Ok(d) = env::var("NAKAR_NIX_PROFILES_DIR")
        && !d.is_empty()
    {
        return PathBuf::from(d);
    }
    PathBuf::from("/nix/var/nix/profiles")
}

pub(crate) fn state_path() -> PathBuf {
    if let Ok(p) = env::var("NAKAR_UPDATE_STATE")
        && !p.is_empty()
    {
        return PathBuf::from(p);
    }
    PathBuf::from("/run/nakar/update.json")
}

/// `version` and `releases.json` (this system) and `versions/release.json` (the newest one published).
fn news_path(which: &str) -> PathBuf {
    if let Ok(d) = env::var("NAKAR_VERSIONS_DIR")
        && !d.is_empty()
    {
        return Path::new(&d).join(which);
    }
    if which == "release.json" {
        return PathBuf::from("/var/lib/nakar/versions/release.json");
    }
    Path::new("/etc/nakar").join(which)
}

/// What a version brought, in the person's language.
fn told(release: &V, language: &str) -> V {
    let text = release["text"]
        .get(language)
        .unwrap_or(&release["text"]["en"]);
    let mut v = json!({"version": release["version"], "date": release["date"], "important": release["important"] == true, "summary": text["summary"].as_str().unwrap_or("")});
    for k in ["new", "better", "fixed", "attention"] {
        v[k] = json!(
            text[k]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(V::as_str)
                .collect::<Vec<_>>()
        );
    }
    v
}

/// The version of this system, what it brought, and what the ones that came after it bring.
fn news() -> V {
    let reads = |which: &str| {
        fs::read(news_path(which))
            .ok()
            .and_then(|t| serde_json::from_slice::<V>(&t).ok())
            .unwrap_or(V::Null)
    };
    let current = fs::read_to_string(news_path("version"))
        .map(|t| t.trim().to_owned())
        .unwrap_or_default();
    let language = nakar_language::locale();
    let published = reads("release.json");
    let list = |v: &V, only: &dyn Fn(&str) -> bool| -> Vec<V> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter(|r| only(r["version"].as_str().unwrap_or("")))
            .map(|r| told(r, &language))
            .collect()
    };
    let pending = list(&published["history"], &|v| {
        nakar_update::releases::newer(v, &current)
    });
    json!({
        "current": current,
        "to": pending.first().map_or(json!(""), |p| p["version"].clone()),
        "important": pending.iter().any(|p| p["important"] == true),
        "pending": pending,
        "history": list(&reads("releases.json"), &|_| true),
    })
}

/// Checks whether a systemd unit is installed on the system.
pub(crate) fn systemd_unit_exists(system: Option<&Connection>, unit: &str) -> bool {
    let Some(bus) = system else {
        return false;
    };
    let Ok(p) = Proxy::new(
        bus,
        "org.freedesktop.systemd1",
        "/org/freedesktop/systemd1",
        "org.freedesktop.systemd1.Manager",
    ) else {
        return false;
    };
    // `LoadUnit` won't do: it succeeds even for units that don't exist
    p.call::<_, _, String>("GetUnitFileState", &(unit,)) // untranslated
        .is_ok_and(|state| !state.is_empty())
}

/// Starts a systemd unit via the system D-Bus (with interactive polkit authorization).
pub(crate) fn systemd_start_unit(system: Option<&Connection>, unit: &str) -> Result<()> {
    let bus =
        system.ok_or_else(|| failure("perm", t("System service manager is not available")))?;
    // untranslated: from here
    let p = Proxy::new(
        bus,
        "org.freedesktop.systemd1",
        "/org/freedesktop/systemd1",
        "org.freedesktop.systemd1.Manager",
    )?;
    // untranslated: to here
    let res = p
        .call_with_flags::<_, _, zbus::zvariant::OwnedObjectPath>(
            "StartUnit", // untranslated
            zbus::proxy::MethodFlags::AllowInteractiveAuth.into(),
            &(unit, "replace"),
        )
        .map(|_| ());
    res.map_err(|e| {
        let s = e.to_string();
        if s.contains("AccessDenied") || s.contains("InteractiveAuthorizationRequired") {
            failure("perm", t("Administrator permission is required"))
        } else {
            failure("apply", t("Could not start the system service"))
        }
    })
}

fn read_file_state() -> V {
    let def = json!({
        "state": "idle",
        "message": "",
        "percent": null,
        "from": "",
        "to": "",
        "version": null,
        "when": 0,
        "error": "",
    });
    let Ok(txt) = fs::read_to_string(state_path()) else {
        return def;
    };
    let Ok(v) = serde_json::from_str::<V>(&txt) else {
        return def;
    };
    if !v.is_object() {
        return def;
    }
    json!({
        "state": v["state"].as_str().unwrap_or("idle"),
        "message": v["message"].as_str().unwrap_or(""),
        "percent": v.get("percent").cloned().unwrap_or(V::Null),
        "from": v["from"].as_str().unwrap_or(""),
        "to": v["to"].as_str().unwrap_or(""),
        "version": v.get("version").cloned().unwrap_or(V::Null),
        "when": v["when"].as_i64().unwrap_or(0),
        "error": v["error"].as_str().unwrap_or(""),
        "offline": v["offline"] == true,
    })
}

/// Watches atomic changes to `/run/nakar/update.json` using inotify (no polling).
pub(crate) fn watch_state(system: Option<Connection>) {
    let path = state_path();
    let Some(parent) = path.parent().map(Path::to_path_buf) else {
        return;
    };
    let Some(fname) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return;
    };
    thread::spawn(move || {
        let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC) };
        if fd < 0 {
            return;
        }
        let Ok(cdir) = CString::new(parent.to_string_lossy().as_bytes()) else {
            unsafe { libc::close(fd) };
            return;
        };
        let mask = libc::IN_MOVED_TO | libc::IN_CLOSE_WRITE | libc::IN_CREATE;
        let wd = unsafe { libc::inotify_add_watch(fd, cdir.as_ptr(), mask) };
        if wd < 0 {
            unsafe { libc::close(fd) };
            return;
        }
        let mut buf = [0u8; 4096];
        loop {
            let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
            if n <= 0 {
                break;
            }
            let mut offset = 0usize;
            let total = n as usize;
            let mut matched = false;
            while offset + std::mem::size_of::<libc::inotify_event>() <= total {
                let ev = unsafe {
                    std::ptr::read_unaligned(buf.as_ptr().add(offset).cast::<libc::inotify_event>())
                };
                let name_start = offset + std::mem::size_of::<libc::inotify_event>();
                let name_end = (name_start + ev.len as usize).min(total);
                if ev.len > 0 && name_start < name_end {
                    let raw = &buf[name_start..name_end];
                    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
                    if std::str::from_utf8(&raw[..end]).ok() == Some(fname.as_str()) {
                        matched = true;
                    }
                }
                offset = name_end;
            }
            if matched && let Ok(data) = read(system.as_ref()) {
                let _ = emit(json!({"event": "system", "data": data}));
            }
        }
        unsafe { libc::close(fd) };
    });
}

fn extract_number(name: &str) -> Option<u64> {
    name.strip_prefix("system-")?
        .strip_suffix("-link")?
        .parse()
        .ok()
}

fn read_generation_meta(dir: &Path, num: u64, current_num: Option<u64>) -> V {
    let real = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let nixos_ver = Some(nakar_update::label(&real))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "NakarOS".into());
    let kernel = fs::read_link(real.join("kernel"))
        .ok()
        .and_then(|p| {
            p.parent()
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    let mtime = fs::symlink_metadata(dir).map(|m| m.mtime()).unwrap_or(0);

    json!({
        "number": num,
        "current": current_num == Some(num),
        "nixosVersion": nixos_ver,
        "kernel": kernel,
        "mtime": mtime,
        "path": dir.to_string_lossy(),
    })
}

pub fn list_generations() -> Vec<V> {
    let pdir = profiles_dir();
    let current_target = fs::read_link(pdir.join("system")).ok();
    let current_num = current_target
        .as_deref()
        .and_then(Path::file_name)
        .and_then(|n| n.to_str())
        .and_then(extract_number);

    let Ok(rd) = fs::read_dir(&pdir) else {
        return Vec::new();
    };
    let mut gens = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if let Some(num) = extract_number(&name) {
            gens.push(read_generation_meta(&e.path(), num, current_num));
        }
    }
    gens.sort_by(|a, b| {
        b["number"]
            .as_u64()
            .unwrap_or(0)
            .cmp(&a["number"].as_u64().unwrap_or(0))
    });
    gens
}

pub fn generations_summary() -> (usize, u64) {
    let gens = list_generations();
    let old = gens.iter().filter(|g| g["current"] != true).count();
    (old, (old as u64) * 350 * 1024 * 1024)
}

fn read_updates_flatpak() -> Vec<V> {
    let Ok(bin) = env::var("NAKAR_FLATPAK_BIN") else {
        return Vec::new();
    };
    if bin.is_empty() {
        return Vec::new();
    }
    let Ok(out) = Command::new(bin)
        .args([
            "remote-ls",
            "--updates",
            "--columns=application,name,version",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let parts: Vec<&str> = l.split('\t').collect();
            if parts.len() >= 2 && !parts[0].trim().is_empty() {
                Some(json!({
                    "id": parts[0].trim(),
                    "name": parts[1].trim(),
                    "version": parts.get(2).copied().unwrap_or("").trim(),
                }))
            } else {
                None
            }
        })
        .collect()
}

pub fn read(system: Option<&Connection>) -> Result<V> {
    let nixos = config::es_nixos();
    let gens = if nixos {
        list_generations()
    } else {
        Vec::new()
    };
    let current = gens
        .iter()
        .find(|g| g["current"] == true)
        .and_then(|g| g["number"].as_u64());
    let flatpak_updates = read_updates_flatpak();
    let status = read_file_state();
    let service_present = systemd_unit_exists(system, "nakar-update.service");
    let has_update_flag = env::var("NAKAR_UPDATE_AVAILABLE").is_ok_and(|v| v == "1" || v == "true")
        || matches!(status["state"].as_str(), Some("ready" | "available"));

    Ok(json!({
        "nixos": nixos,
        "servicePresent": service_present,
        "status": status,
        "news": news(),
        "create": create_info(service_present),
        "currentGeneration": current,
        "generations": gens,
        "flatpakUpdates": flatpak_updates,
        "systemUpdate": has_update_flag,
        "updateAvailable": has_update_flag || !flatpak_updates.is_empty(),
    }))
}

fn read_packages_gen(gen_path: &Path) -> BTreeMap<String, String> {
    let mut pkgs = BTreeMap::new();
    if let Ok(txt) = fs::read_to_string(gen_path.join("packages.json"))
        && let Ok(v) = serde_json::from_str::<V>(&txt)
        && let Some(obj) = v.as_object()
    {
        for (k, val) in obj {
            pkgs.insert(k.clone(), val.as_str().unwrap_or("").to_string());
        }
        return pkgs;
    }
    if let Ok(rd) = fs::read_dir(gen_path.join("sw/bin")) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            pkgs.insert(name, String::new());
        }
    }
    pkgs
}

/// Compares two installed generations and returns what was added, removed, or changed.
pub fn diff(opt: &V) -> Result<V> {
    let from_n = opt["from"]
        .as_u64()
        .ok_or_else(|| failure("input", t("Specify the source generation (“from”)")))?;
    let to_n = opt["to"]
        .as_u64()
        .ok_or_else(|| failure("input", t("Specify the target generation (“to”)")))?;
    let pdir = profiles_dir();
    let p_from = pdir.join(format!("system-{from_n}-link"));
    let p_to = pdir.join(format!("system-{to_n}-link"));
    ensure!(
        p_from.exists() && p_to.exists(),
        failure(
            "format",
            t("One of the selected generations does not exist")
        )
    );

    if let Ok(bin) = env::var("NAKAR_NIX_DIFF_BIN")
        && !bin.is_empty()
        && let Ok(out) = Command::new(bin).args([&p_from, &p_to]).output()
        && out.status.success()
        && let Ok(mut parsed) = serde_json::from_slice::<V>(&out.stdout)
    {
        parsed["ok"] = json!(true);
        parsed["from"] = json!(from_n);
        parsed["to"] = json!(to_n);
        return Ok(parsed);
    }

    let a = read_packages_gen(&p_from);
    let b = read_packages_gen(&p_to);
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();

    for k in keys {
        match (a.get(k), b.get(k)) {
            (None, Some(v)) => added.push(json!({"name": k, "version": v})),
            (Some(v), None) => removed.push(json!({"name": k, "version": v})),
            (Some(v1), Some(v2)) if v1 != v2 => {
                changed.push(json!({"name": k, "from": v1, "to": v2}));
            }
            _ => {}
        }
    }

    Ok(json!({
        "ok": true,
        "from": from_n,
        "to": to_n,
        "added": added,
        "removed": removed,
        "changed": changed,
    }))
}

/// Starts `nakar-look.service` to find out whether there is a new version, without downloading it.
pub fn look(system: Option<&Connection>) -> Result<V> {
    systemd_start_unit(system, "nakar-look.service")?;
    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Starts `nakar-update.service` to download and stage the new version.
pub fn update(system: Option<&Connection>) -> Result<V> {
    systemd_start_unit(system, "nakar-update.service")?;
    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Starts `nakar-version@N.service` to stage version N for the next boot.
pub fn back(opt: &V, system: Option<&Connection>) -> Result<V> {
    let gen_num = opt["generation"]
        .as_u64()
        .ok_or_else(|| failure("input", t("Specify the generation number to switch to")))?;
    let p = profiles_dir().join(format!("system-{gen_num}-link"));
    ensure!(
        p.exists(),
        failure("format", t("That system generation does not exist"))
    );
    let unit = format!("nakar-version@{gen_num}.service");
    systemd_start_unit(system, &unit)?;
    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

/// Starts `nakar-clean.service` to remove old versions (+30 days, keeping the last 3).
pub fn clean(system: Option<&Connection>) -> Result<V> {
    systemd_start_unit(system, "nakar-clean.service")?;
    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

/// The part of the system config written by NakarOS; absent on the installer ISO.
fn machine_recipe() -> Option<String> {
    let path = env::var_os("NAKAR_MACHINE_NIX")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/nixos/nakaros-machine.nix"));
    fs::read_to_string(path).ok()
}

/// Whether the tools to create themes and apps are present and can be installed.
fn create_info(svc: bool) -> V {
    let recipe = machine_recipe();
    json!({
        "canSwitch": svc && recipe.is_some(),
        "active": recipe.is_some_and(|s| s.contains("nakar.create.enable = true")),
    })
}

/// Starts `nakar-create@put.service` or `nakar-create@remove.service` for the next boot.
pub fn create(opt: &V, system: Option<&Connection>) -> Result<V> {
    let unit = match opt["on"].as_bool() {
        Some(true) => "nakar-create@put.service",
        Some(false) => "nakar-create@remove.service",
        None => bail!(failure("input", t("Choose whether to add or remove them"))),
    };
    systemd_start_unit(system, unit)?;
    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

/// NVIDIA graphics card info and whether the proprietary/free driver can be toggled.
pub(crate) fn graphics_info(system: Option<&Connection>) -> V {
    let eq = machine::read().unwrap_or_else(|_| json!({"gpus": []}));
    let gpus: Vec<String> = eq["gpus"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(V::as_str)
        .map(ToString::to_string)
        .collect();
    let nvidia_name = gpus
        .iter()
        .find(|g| g.to_lowercase().contains("nvidia"))
        .cloned()
        .unwrap_or_default();
    let has_nvidia = !nvidia_name.is_empty();
    let report = nakar_machine::detect(Path::new("/"));
    let recipe = machine_recipe();
    let cfg_exists = recipe.is_some();
    let nvidia_active = recipe.is_some_and(|s| s.contains("hardware.nvidia"));
    let svc = systemd_unit_exists(system, "nakar-update.service");
    json!({
        "hasNvidia": has_nvidia,
        "name": nvidia_name,
        "nvidiaActive": nvidia_active,
        "canSwitch": has_nvidia && cfg_exists && svc,
        "two": nakar_machine::graphics::strong(&report).is_some(),
        "power": nakar_machine::graphics::power(Path::new("/"), Some(&config::config_dir())),
    })
}

/// Starts `nakar-graphics@nvidia.service` or `nakar-graphics@free.service` for the next boot.
/// With `power`, which card draws the desktop from the next session on.
pub fn graphics(opt: &V, system: Option<&Connection>) -> Result<V> {
    if let Some(power) = opt["power"].as_bool() {
        let at = config::config_dir().join("nakar/graphics");
        config::write_atomic(&at, if power { b"power\n" } else { b"save\n" })?;
        let mut data = read(system)?;
        data["ok"] = json!(true);
        data["gpu"] = graphics_info(system);
        return Ok(data);
    }
    let driver = opt["driver"].as_str().unwrap_or("");
    let unit = match driver {
        "nvidia" => "nakar-graphics@nvidia.service",
        "free" => "nakar-graphics@free.service",
        _ => bail!(failure("input", t("Unrecognized graphics driver"))),
    };
    systemd_start_unit(system, unit)?;
    let mut data = read(system)?;
    data["ok"] = json!(true);
    data["gpu"] = graphics_info(system);
    Ok(data)
}

/// Reboots the computer via `org.freedesktop.login1` after explicit confirmation.
pub fn restart(opt: &V, system: Option<&Connection>) -> Result<V> {
    ensure!(
        opt["confirm"] == true,
        failure("input", t("Confirmation is required before restarting"))
    );
    let bus =
        system.ok_or_else(|| failure("perm", t("System session service is not available")))?;
    // untranslated: from here
    let p = Proxy::new(
        bus,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )?;
    p.call::<_, _, ()>("Reboot", &(true,))
        // untranslated: to here
        .map_err(|_| failure("perm", t("Could not restart the computer")))?;
    Ok(json!({"ok": true}))
}
