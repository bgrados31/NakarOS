//! Printers via CUPS (`lpstat`, `lpadmin`, `lpoptions`, `cupsenable`, `cupsdisable`, `lp`, `cancel`),
//! or via mock file `NAKAR_CUPS_MOCK` in isolated tests.
use super::*;
use std::process::Command;
use zbus::blocking::Connection;

/// Starts `cups.socket` via systemd1 on the system D-Bus (with interactive polkit authorization).
pub fn start_service(system: Option<&Connection>) -> Result<V> {
    if mock_path().is_some() {
        let mut r = read()?;
        r["ok"] = json!(true);
        return Ok(r);
    }
    system::systemd_start_unit(system, "cups.socket")
        .map_err(|_| failure("perm", t("Could not start the printing service")))?;
    let mut r = read()?;
    r["ok"] = json!(true);
    Ok(r)
}

fn mock_path() -> Option<PathBuf> {
    env::var_os("NAKAR_CUPS_MOCK")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

fn cups_available() -> bool {
    if mock_path().is_some() {
        return true;
    }
    if env::var("DBUS_SYSTEM_BUS_ADDRESS").is_ok_and(|s| s.contains("/nonexistent")) {
        return false;
    }
    Path::new("/run/cups/cups.sock").exists()
        || env::var_os("CUPS_SERVER").is_some_and(|s| !s.is_empty())
}

fn read_mock(path: &Path) -> Result<V> {
    let mut v: V = serde_json::from_str(&fs::read_to_string(path)?)?;
    v["present"] = json!(true);
    Ok(v)
}

fn write_mock(path: &Path, v: &V) -> Result<()> {
    config::write_atomic(path, serde_json::to_string_pretty(v)?.as_bytes())
}

pub fn read() -> Result<V> {
    if let Some(mp) = mock_path() {
        return read_mock(&mp);
    }
    if !cups_available() {
        return Ok(json!({
            "present": false,
            "reason": t("The printing service (CUPS) is not running on this computer."),
            "printers": [],
            "jobs": [],
        }));
    }

    let def_out = Command::new("lpstat").arg("-d").output().ok();
    let default_name = def_out
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .rsplit(':')
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .unwrap_or_default();

    let mut printers = Vec::new();
    if let Ok(out) = Command::new("lpstat").args(["-p", "-v"]).output()
        && out.status.success()
    {
        let txt = String::from_utf8_lossy(&out.stdout);
        let mut uris = std::collections::HashMap::<String, String>::new();
        for l in txt.lines() {
            if let Some(rest) = l
                .strip_prefix("device for ") // untranslated
                .or_else(|| l.strip_prefix("dispositivo para ")) // untranslated
                && let Some((name, uri)) = rest.split_once(':')
            {
                uris.insert(name.trim().to_string(), uri.trim().to_string());
            }
        }
        for l in txt.lines() {
            if let Some(rest) = l
                .strip_prefix("printer ")
                .or_else(|| l.strip_prefix("la impresora ")) // untranslated
                && let Some(name) = rest.split_whitespace().next()
            {
                let low = l.to_lowercase();
                let state = if low.contains("disabled") || low.contains("deshabilitada") {
                    "paused"
                } else if low.contains("printing") || low.contains("imprimiendo") {
                    "printing"
                } else {
                    "idle"
                };
                printers.push(json!({
                    "name": name,
                    "uri": uris.get(name).cloned().unwrap_or_default(),
                    "state": state,
                    "default": name == default_name,
                    "model": "",
                }));
            }
        }
    }

    let mut jobs = Vec::new();
    if let Ok(out) = Command::new("lpstat").arg("-o").output()
        && out.status.success()
    {
        for l in String::from_utf8_lossy(&out.stdout).lines() {
            let parts: Vec<&str> = l.split_whitespace().collect();
            if parts.len() >= 3 {
                let job_id = parts[0];
                let printer = job_id.rsplit_once('-').map_or(job_id, |(p, _)| p);
                jobs.push(json!({
                    "id": job_id,
                    "printer": printer,
                    "user": parts[1],
                    "size": parts[2],
                    "state": "pending",
                }));
            }
        }
    }

    Ok(json!({
        "present": true,
        "printers": printers,
        "jobs": jobs,
    }))
}

pub fn default(opt: &V) -> Result<V> {
    let name = opt["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing printer name")))?;
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        let mut found = false;
        if let Some(arr) = st["printers"].as_array_mut() {
            for p in arr.iter_mut() {
                let eq = p["name"].as_str() == Some(name);
                if eq {
                    found = true;
                }
                p["default"] = json!(eq);
            }
        }
        ensure!(found, failure("format", t("Printer not found")));
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }
    let st = Command::new("lpoptions")
        .args(["-d", name])
        .status()
        .map_err(|_| failure("tool", t("lpoptions not found")))?;
    ensure!(
        st.success(),
        failure("apply", t("Could not set as default"))
    );
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn pause(opt: &V) -> Result<V> {
    let name = opt["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing printer name")))?;
    let paused = opt["paused"].as_bool().unwrap_or(true);
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        let mut found = false;
        if let Some(arr) = st["printers"].as_array_mut() {
            for p in arr.iter_mut() {
                if p["name"].as_str() == Some(name) {
                    p["state"] = json!(if paused { "paused" } else { "idle" });
                    found = true;
                }
            }
        }
        ensure!(found, failure("format", t("Printer not found")));
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }
    let cmd = if paused { "cupsdisable" } else { "cupsenable" };
    let st = Command::new(cmd)
        .arg(name)
        .status()
        .map_err(|_| failure("tool", t("CUPS utilities are missing")))?;
    ensure!(
        st.success(),
        failure("perm", t("Could not change printer state"))
    );
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn probe(opt: &V) -> Result<V> {
    let name = opt["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing printer name")))?;
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        let exists = st["printers"]
            .as_array()
            .is_some_and(|a| a.iter().any(|p| p["name"].as_str() == Some(name)));
        ensure!(exists, failure("format", t("Printer not found")));
        let next_id = st["jobs"].as_array().map_or(1, Vec::len) + 1;
        if let Some(jobs) = st["jobs"].as_array_mut() {
            jobs.push(json!({
                "id": format!("{name}-{next_id}"),
                "printer": name,
                "title": t("NakarOS test page"),
                "state": "printing",
            }));
        }
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }
    let mut tmp = tempfile::Builder::new().suffix(".txt").tempfile()?;
    writeln!(
        tmp,
        "{}\n{}\n",
        t("NakarOS test page"),
        nakar_language::tr!("Printer: {name}", name = name)
    )?;
    let st = Command::new("lp")
        .args(["-d", name, "-t", t("NakarOS test page")])
        .arg(tmp.path())
        .status()
        .map_err(|_| failure("tool", t("lp command not found")))?;
    ensure!(
        st.success(),
        failure("apply", t("Could not send test page"))
    );
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn add(opt: &V) -> Result<V> {
    let name = opt["name"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.contains(' ') && !s.contains('/'))
        .ok_or_else(|| failure("input", t("Enter a printer name without spaces")))?;
    let uri = opt["uri"]
        .as_str()
        .map(str::trim)
        .filter(|s| s.contains("://"))
        .ok_or_else(|| {
            failure(
                "input",
                t("Enter a valid address (for example, ipp://192.168.1.50/ipp/print)"),
            )
        })?;
    let model = opt["model"].as_str().unwrap_or("everywhere").trim();

    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        if let Some(arr) = st["printers"].as_array_mut() {
            ensure!(
                !arr.iter().any(|p| p["name"].as_str() == Some(name)),
                failure("busy", t("A printer with that name already exists"))
            );
            let is_first = arr.is_empty();
            arr.push(json!({
                "name": name,
                "uri": uri,
                "model": model,
                "state": "idle",
                "default": is_first,
            }));
        }
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }

    let st = Command::new("lpadmin")
        .args(["-p", name, "-E", "-v", uri, "-m", model])
        .status()
        .map_err(|_| failure("tool", t("lpadmin not found")))?;
    ensure!(
        st.success(),
        failure(
            "perm",
            t("Could not add printer. Administrator permission may be required.")
        )
    );
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn remove(opt: &V) -> Result<V> {
    let name = opt["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing printer name")))?;
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        if let Some(arr) = st["printers"].as_array_mut() {
            let before = arr.len();
            arr.retain(|p| p["name"].as_str() != Some(name));
            ensure!(
                arr.len() < before,
                failure("format", t("Printer not found"))
            );
        }
        if let Some(jobs) = st["jobs"].as_array_mut() {
            jobs.retain(|j| j["printer"].as_str() != Some(name));
        }
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }
    let st = Command::new("lpadmin")
        .args(["-x", name])
        .status()
        .map_err(|_| failure("tool", t("lpadmin not found")))?;
    ensure!(st.success(), failure("perm", t("Could not remove printer")));
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn cancel_job(opt: &V) -> Result<V> {
    let id = opt["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| failure("input", t("Missing job ID")))?;
    if let Some(mp) = mock_path() {
        let mut st = read_mock(&mp)?;
        if let Some(jobs) = st["jobs"].as_array_mut() {
            jobs.retain(|j| j["id"].as_str() != Some(id));
        }
        write_mock(&mp, &st)?;
        st["ok"] = json!(true);
        return Ok(st);
    }
    let st = Command::new("cancel")
        .arg(id)
        .status()
        .map_err(|_| failure("tool", t("cancel command not found")))?;
    ensure!(st.success(), failure("apply", t("Could not cancel job")));
    let mut data = read()?;
    data["ok"] = json!(true);
    Ok(data)
}
