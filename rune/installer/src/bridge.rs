//! Subprocess bridges for `nakar installer`, `nakar settings input apply`,
//! `nmcli` Wi-Fi, timezone clock offset, power supply check, and progress file polling.
use crate::model::{AirState, ComputerInfo, DiskInfo, KeyboardPrinted, PlacesData, WifiNet};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

pub fn nakar_bin() -> String {
    env::var("NAKAR_BIN").unwrap_or_else(|_| "nakar".into()) // untranslated
}

fn run_json(bin: &str, args: &[&str]) -> Option<Value> {
    let out = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

pub fn load_places() -> PlacesData {
    let bin = nakar_bin();
    run_json(&bin, &["installer", "places"]) // untranslated
        .map(|v| PlacesData::from_json(&v))
        .unwrap_or_default()
}

pub fn guess_place() -> Option<String> {
    if let Ok(z) = env::var("NAKAR_INSTALLER_MOCK_ZONE") {
        return (!z.is_empty()).then_some(z);
    }
    let bin = nakar_bin();
    run_json(&bin, &["installer", "place"]) // untranslated
        .and_then(|v| v.get("zone").and_then(Value::as_str).map(ToString::to_string))
        .filter(|s| !s.is_empty())
}

pub fn load_keyboard(layout: &str, variant: &str) -> Option<KeyboardPrinted> {
    let bin = nakar_bin();
    let v = if variant.is_empty() {
        run_json(&bin, &["installer", "keyboard", layout]) // untranslated
    } else {
        run_json(&bin, &["installer", "keyboard", layout, variant]) // untranslated
    }?;
    Some(KeyboardPrinted::from_json(&v))
}

pub fn apply_keyboard(layout: &str, variant: &str) {
    let payload = json!({"keyboard": {"layouts": [layout], "variants": [variant]}}).to_string();
    let _ = Command::new(nakar_bin())
        .args(["settings", "input", "apply", &payload]) // untranslated
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn load_computer() -> ComputerInfo {
    if let Ok(p) = env::var("NAKAR_INSTALLER_MOCK_COMPUTER")
        && let Ok(txt) = fs::read_to_string(&p)
        && let Ok(v) = serde_json::from_str::<Value>(&txt)
    {
        return ComputerInfo::from_json(&v);
    }
    let bin = nakar_bin();
    run_json(&bin, &["installer", "computer"]) // untranslated
        .map(|v| ComputerInfo::from_json(&v))
        .unwrap_or_default()
}

pub fn load_disks() -> Option<(bool, u64, Vec<DiskInfo>)> {
    if let Ok(p) = env::var("NAKAR_INSTALLER_MOCK_DISKS")
        && let Ok(txt) = fs::read_to_string(&p)
        && let Ok(v) = serde_json::from_str::<Value>(&txt)
    {
        return parse_disks_json(&v);
    }
    let bin = nakar_bin();
    // Direct in rehearsal/test mode; via pkexec on the live disc
    let v = if env::var("NAKAR_INSTALLER_RUN").is_ok() {
        run_json(&bin, &["installer", "disks"]) // untranslated
    } else {
        run_json("pkexec", &[&bin, "installer", "disks"]) // untranslated
    }?;
    parse_disks_json(&v)
}

fn parse_disks_json(v: &Value) -> Option<(bool, u64, Vec<DiskInfo>)> {
    let efi = v.get("efi").and_then(Value::as_bool).unwrap_or(true);
    let tight = v.get("tight").and_then(Value::as_u64).unwrap_or(20 * 1_073_741_824);
    let disks = v
        .get("disks")
        .and_then(Value::as_array)?
        .iter()
        .filter_map(DiskInfo::from_json)
        .collect();
    Some((efi, tight, disks))
}

pub fn zone_offset_minutes(zone: &str) -> Option<i32> {
    if zone.is_empty() {
        return None;
    }
    let out = Command::new("date") // untranslated
        .arg("+%z")
        .env("TZ", zone)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.len() != 5 {
        return None;
    }
    let sign = if s.starts_with('-') { -1 } else { 1 };
    let hh: i32 = s[1..3].parse().ok()?;
    let mm: i32 = s[3..5].parse().ok()?;
    Some(sign * (hh * 60 + mm))
}

pub fn is_plugged_in() -> bool {
    if let Ok(v) = env::var("NAKAR_INSTALLER_MOCK_PLUGGED") {
        return v != "0" && v != "false";
    }
    let Ok(rd) = fs::read_dir("/sys/class/power_supply") else { return true };
    let mut saw_battery = false;
    let mut any_online = false;
    for ent in rd.flatten() {
        let p = ent.path();
        let kind = fs::read_to_string(p.join("type")).unwrap_or_default();
        if kind.trim() == "Battery" { // untranslated
            saw_battery = true;
            let st = fs::read_to_string(p.join("status")).unwrap_or_default();
            if st.trim() != "Discharging" { // untranslated
                any_online = true;
            }
        } else if kind.trim() == "Mains" { // untranslated
            let on = fs::read_to_string(p.join("online")).unwrap_or_default();
            if on.trim() == "1" {
                any_online = true;
            }
        }
    }
    !saw_battery || any_online
}

pub fn poll_air(scan: bool) -> AirState {
    if let Ok(p) = env::var("NAKAR_INSTALLER_MOCK_AIR")
        && let Ok(txt) = fs::read_to_string(&p)
        && let Ok(v) = serde_json::from_str::<Value>(&txt)
    {
        let list = v
            .get("list")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|n| WifiNet {
                        name: n.get("name").and_then(Value::as_str).unwrap_or("").into(),
                        strength: n.get("strength").and_then(Value::as_f64).unwrap_or(0.5) as f32,
                        secure: n.get("secure").and_then(Value::as_bool).unwrap_or(true),
                        known: n.get("known").and_then(Value::as_bool).unwrap_or(false),
                        connected: n.get("connected").and_then(Value::as_bool).unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default();
        return AirState {
            wired: v.get("wired").and_then(Value::as_bool).unwrap_or(false),
            has_wifi: v.get("wifi").and_then(Value::as_bool).unwrap_or(true),
            wifi_on: v.get("on").and_then(Value::as_bool).unwrap_or(true),
            list,
            busy: String::new(),
            wrong: String::new(),
        };
    }

    let mut st = AirState::default();
    if let Ok(out) = Command::new("nmcli").args(["-t", "-f", "TYPE,STATE", "dev"]).output() // untranslated
        && out.status.success()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let mut sp = line.split(':');
            let ty = sp.next().unwrap_or("");
            let state = sp.next().unwrap_or("");
            if ty == "ethernet" && state == "connected" {
                st.wired = true;
            }
            if ty == "wifi" {
                st.has_wifi = true;
            }
        }
    }
    if let Ok(out) = Command::new("nmcli").args(["radio", "wifi"]).output() // untranslated
        && out.status.success()
    {
        st.wifi_on = String::from_utf8_lossy(&out.stdout).trim() == "enabled";
    }
    if st.has_wifi && st.wifi_on {
        let rescan = if scan { "auto" } else { "no" }; // untranslated
        if let Ok(out) = Command::new("nmcli") // untranslated
            .args(["-t", "-f", "SSID,SIGNAL,SECURITY,ACTIVE", "dev", "wifi", "list", "--rescan", rescan])
            .output()
            && out.status.success()
        {
            let mut seen = std::collections::HashSet::new();
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() < 4 { continue; }
                let ssid = parts[0].trim();
                if ssid.is_empty() || !seen.insert(ssid.to_string()) { continue; }
                let sig: f32 = parts[1].parse::<f32>().unwrap_or(0.0) / 100.0;
                let sec = !parts[2].is_empty() && parts[2] != "--";
                let active = parts[3] == "yes";
                st.list.push(WifiNet {
                    name: ssid.to_string(),
                    strength: sig.clamp(0.05, 1.0),
                    secure: sec,
                    known: active,
                    connected: active,
                });
            }
            st.list.sort_by(|a, b| {
                b.connected.cmp(&a.connected).then_with(|| {
                    b.strength.partial_cmp(&a.strength).unwrap_or(std::cmp::Ordering::Equal)
                })
            });
        }
    }
    st
}

pub fn wifi_turn_on() {
    let _ = Command::new("nmcli").args(["radio", "wifi", "on"]).status(); // untranslated
}

pub fn wifi_join(ssid: &str, psk: &str) -> bool {
    if env::var("NAKAR_INSTALLER_MOCK_AIR").is_ok() {
        return psk.is_empty() || psk.len() >= 8;
    }
    let mut cmd = Command::new("nmcli"); // untranslated
    cmd.args(["dev", "wifi", "connect", ssid]);
    if !psk.is_empty() {
        cmd.args(["password", psk]);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn start_install_process(answers_json: String) -> Result<(), String> {
    let bin = nakar_bin();
    let mut cmd = if env::var("NAKAR_INSTALLER_RUN").is_ok() {
        let mut c = Command::new(&bin);
        c.args(["installer", "install"]); // untranslated
        c
    } else {
        let mut c = Command::new("pkexec"); // untranslated
        c.args([
            "systemd-inhibit",
            "--what=sleep:idle:handle-lid-switch",
            "--who=NakarOS",
            "--why=Installing",
            &bin,
            "installer",
            "install",
        ]);
        c
    };
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut sin) = child.stdin.take() {
        let _ = sin.write_all(answers_json.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn read_progress_file(run_dir: &str) -> Option<Value> {
    let p = Path::new(run_dir).join("installer.json");
    let txt = fs::read_to_string(p).ok()?;
    serde_json::from_str(&txt).ok()
}

pub fn pid_alive(pid: u64) -> bool {
    pid > 0 && Path::new(&format!("/proc/{pid}")).is_dir()
}

pub fn launch_reboot() {
    let _ = Command::new("systemctl").arg("reboot").spawn(); // untranslated
}

pub fn launch_partition_manager() {
    let _ = Command::new("partitionmanager") // untranslated
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn ensure_world_png() -> String {
    let path = env::temp_dir().join("nakar-installer-world-v1.png");
    if !path.is_file() {
        let bytes: &[u8] = include_bytes!("../../../apps/installer/map/world.png");
        let _ = fs::write(&path, bytes);
    }
    path.to_string_lossy().into_owned()
}
