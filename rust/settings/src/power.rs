//! Power: profile (power-profiles-daemon), `~/.config/nakar/power.json` (watched by `nakar service`),
//! and screen lock in `kscreenlockerrc` (`org.kde.screensaver configure`).
use super::*;
use zbus::blocking::{Connection, Proxy};

fn power_json_path() -> PathBuf {
    config::config_dir().join("nakar/power.json")
}

fn read_power_profile(system: Option<&Connection>) -> (bool, String, Vec<String>) {
    let Some(bus) = system else {
        return (false, "balanced".into(), vec![]);
    };
    for (dest, path, iface) in [
        (
            "org.freedesktop.UPower.PowerProfiles",
            "/org/freedesktop/UPower/PowerProfiles",
            "org.freedesktop.UPower.PowerProfiles",
        ),
        (
            "net.hadess.PowerProfiles",
            "/net/hadess/PowerProfiles",
            "net.hadess.PowerProfiles",
        ),
    ] {
        if let Ok(p) = Proxy::new(bus, dest, path, iface)
            && let Ok(active) = p.get_property::<String>("ActiveProfile")
        {
            let mut profiles = vec!["power-saver".into(), "balanced".into()];
            if let Ok(raw) = p
                .get_property::<Vec<std::collections::HashMap<String, zbus::zvariant::OwnedValue>>>(
                    "Profiles",
                )
            {
                let parsed: Vec<String> = raw
                    .into_iter()
                    .filter_map(|m| String::try_from(m.get("Profile")?.clone()).ok())
                    .collect();
                if !parsed.is_empty() {
                    profiles = parsed;
                }
            }
            return (true, active, profiles);
        }
    }
    (false, "balanced".into(), vec![])
}

fn set_power_profile(system: Option<&Connection>, profile: &str) -> Result<()> {
    let bus =
        system.ok_or_else(|| failure("perm", t("Power profiles service is not available")))?;
    for (dest, path, iface) in [
        (
            "org.freedesktop.UPower.PowerProfiles",
            "/org/freedesktop/UPower/PowerProfiles",
            "org.freedesktop.UPower.PowerProfiles",
        ),
        (
            "net.hadess.PowerProfiles",
            "/net/hadess/PowerProfiles",
            "net.hadess.PowerProfiles",
        ),
    ] {
        if let Ok(p) = Proxy::new(bus, dest, path, iface)
            && p.set_property("ActiveProfile", profile).is_ok()
        {
            return Ok(());
        }
    }
    bail!(failure("perm", t("Could not change power profile")))
}

/// The one that turns the screen off, suspends and minds the lid is KDE's service: it is told in its own file.
/// `power.json` is ours, and also serves whoever starts without that service.
fn hand_over(session: Option<&Connection>, saved: &V) -> Result<()> {
    let file = config::config_dir().join("powerdevilrc");
    let mut edits: Vec<(String, &str, String)> = Vec::new();
    for (profile, ours) in [
        ("AC", "ac"),
        ("Battery", "battery"),
        ("LowBattery", "battery"),
    ] {
        let sect = &saved[ours];
        let secs = |min: &str, ms: &str| {
            sect[ms]
                .as_u64()
                .map_or_else(|| sect[min].as_u64().unwrap_or(0) * 60, |ms| ms / 1000)
        };
        let (off, sleep) = (
            secs("screenOffMin", "screenOffMs"),
            secs("suspendMin", "suspendMs"),
        );
        let lid = match sect["lidAction"].as_str() {
            Some("nothing") => 0,
            Some("hibernate") => 2,
            Some("lock") => 32,
            _ => 1,
        };
        let (screen, suspend) = (
            format!("{profile}][Display"),
            format!("{profile}][SuspendAndShutdown"),
        );
        edits.push((
            screen.clone(),
            "TurnOffDisplayWhenIdle",
            (off > 0).to_string(),
        ));
        edits.push((screen.clone(), "DimDisplayWhenIdle", (off > 0).to_string()));
        if off > 0 {
            edits.push((
                screen.clone(),
                "TurnOffDisplayIdleTimeoutSec",
                off.to_string(),
            ));
            edits.push((screen, "DimDisplayIdleTimeoutSec", (off / 2).to_string()));
        }
        edits.push((
            suspend.clone(),
            "AutoSuspendAction",
            u8::from(sleep > 0).to_string(),
        ));
        if sleep > 0 {
            edits.push((
                suspend.clone(),
                "AutoSuspendIdleTimeoutSec",
                sleep.to_string(),
            ));
        }
        edits.push((suspend, "LidAction", lid.to_string()));
    }
    let news: Vec<(&str, &str, Option<String>)> = edits
        .iter()
        .filter(|(group, key, value)| config::ini_get(&file, group, key).as_ref() != Some(value))
        .map(|(group, key, value)| (group.as_str(), *key, Some(value.clone())))
        .collect();
    if news.is_empty() {
        return Ok(());
    }
    config::ini_tell(session, &file, &news)?;
    if let Some(bus) = session
        && let Ok(p) = Proxy::new(
            bus,
            "org.kde.Solid.PowerManagement",
            "/org/kde/Solid/PowerManagement",
            "org.kde.Solid.PowerManagement",
        )
    {
        let _ = p.call::<_, _, ()>("refreshStatus", &());
    }
    Ok(())
}

/// Before signing in: what Settings shows is what the computer will do.
pub fn prepare() -> Result<()> {
    hand_over(None, &read_power_json())
}

/// Minutes left until empty and until full, according to UPower.
fn time_left(system: Option<&Connection>) -> (V, V) {
    let minutes = |key: &str| {
        system
            .and_then(|bus| {
                Proxy::new(
                    bus,
                    "org.freedesktop.UPower",
                    "/org/freedesktop/UPower/devices/DisplayDevice",
                    "org.freedesktop.UPower.Device",
                )
                .ok()?
                .get_property::<i64>(key)
                .ok()
            })
            .filter(|s| *s > 0)
            .map_or(V::Null, |s| json!(s / 60))
    };
    (minutes("TimeToEmpty"), minutes("TimeToFull"))
}

fn read_power_json() -> V {
    let def = json!({
        "ac": { "screenOffMin": 10, "suspendMin": 0, "lidAction": "suspend" },
        "battery": { "screenOffMin": 5, "suspendMin": 15, "lidAction": "suspend" },
        "lockOnSuspend": true,
    });
    let Ok(data) = fs::read(power_json_path()) else {
        return def;
    };
    let Ok(mut v) = serde_json::from_slice::<V>(&data) else {
        return def;
    };
    if !v.is_object() {
        return def;
    }
    if !v["ac"].is_object() {
        v["ac"] = def["ac"].clone();
    }
    if !v["battery"].is_object() {
        v["battery"] = def["battery"].clone();
    }
    if !v["lockOnSuspend"].is_boolean() {
        v["lockOnSuspend"] = json!(true);
    }
    v
}

fn power_supply_dir() -> PathBuf {
    env::var_os("NAKAR_POWER_SUPPLY_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/sys/class/power_supply"))
}

fn read_charge_limit() -> (bool, u32, Option<PathBuf>) {
    let dir = power_supply_dir();
    let Ok(rd) = fs::read_dir(dir) else {
        return (false, 100, None);
    };
    for e in rd.flatten() {
        let p = e.path();
        if fs::read_to_string(p.join("type"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
            != "Battery"
        {
            continue;
        }
        for fname in ["charge_control_end_threshold", "charge_stop_threshold"] {
            let f = p.join(fname);
            if let Ok(s) = fs::read_to_string(&f)
                && let Ok(val) = s.trim().parse::<u32>()
            {
                return (true, val.clamp(50, 100), Some(f));
            }
        }
    }
    (false, 100, None)
}

fn read_battery_history(system: Option<&Connection>) -> Vec<V> {
    let mut pts: Vec<V> = Vec::new();
    if let Some(bus) = system {
        for path in [
            "/org/freedesktop/UPower/devices/battery_BAT0",
            "/org/freedesktop/UPower/devices/battery_BAT1",
            "/org/freedesktop/UPower/devices/DisplayDevice",
        ] {
            if let Ok(p) = Proxy::new(
                bus,
                "org.freedesktop.UPower",
                path,
                "org.freedesktop.UPower.Device",
            ) && let Ok(raw) =
                p.call::<_, _, Vec<(u32, f64, u32)>>("GetHistory", &("charge", 86400u32, 48u32))
            {
                for (ts, val, state) in raw {
                    if (0.0..=100.0).contains(&val) && ts > 0 {
                        pts.push(json!({
                            "ts": ts,
                            "percent": val.round() as u32,
                            "charging": state == 1 || state == 4,
                        }));
                    }
                }
                if !pts.is_empty() {
                    pts.sort_by_key(|v| v["ts"].as_u64().unwrap_or(0));
                    return pts;
                }
            }
        }
    }
    let local = config::state_dir().join("nakar/battery-24h.json");
    if let Ok(txt) = fs::read_to_string(&local)
        && let Ok(v) = serde_json::from_str::<V>(&txt)
        && let Some(arr) = v.as_array()
    {
        return arr.clone();
    }
    pts
}

pub fn read(system: Option<&Connection>) -> Result<V> {
    let (prof_present, profile, profiles) = read_power_profile(system);
    let saved = read_power_json();
    let lock = config::config_dir().join("kscreenlockerrc");

    let lock_min: u64 = config::ini_get(&lock, "Daemon", "Timeout")
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let autolock = config::ini_get(&lock, "Daemon", "Autolock").is_none_or(|s| s != "false");
    let lock_on_suspend = config::ini_get(&lock, "Daemon", "LockOnResume")
        .map(|s| s != "false")
        .unwrap_or_else(|| saved["lockOnSuspend"].as_bool().unwrap_or(true));

    let bat = machine::read_battery();
    let bat_present = bat["present"] == true;
    let (charge_limit_present, charge_limit, _) = if bat_present {
        read_charge_limit()
    } else {
        (false, 100, None)
    };
    let history = if bat_present {
        read_battery_history(system)
    } else {
        Vec::new()
    };
    let (to_empty, to_full) = time_left(system);

    let ac_off = saved["ac"]["screenOffMin"].as_u64().unwrap_or(10);
    let ac_its = saved["ac"]["suspendMin"].as_u64().unwrap_or(0);
    let ac_lid = saved["ac"]["lidAction"].as_str().unwrap_or("suspend");
    let bat_off = saved["battery"]["screenOffMin"].as_u64().unwrap_or(5);
    let bat_its = saved["battery"]["suspendMin"].as_u64().unwrap_or(15);
    let bat_lid = saved["battery"]["lidAction"].as_str().unwrap_or("suspend");
    let eff_lock = if autolock { lock_min } else { 0 };

    let mut modified = Vec::new();
    if prof_present && profile != "balanced" {
        modified.push("profile");
    }
    if ac_off != 10 || ac_its != 0 || ac_lid != "suspend" {
        modified.push("ac");
    }
    if bat_present && (bat_off != 5 || bat_its != 15 || bat_lid != "suspend") {
        modified.push("battery");
    }
    if eff_lock != 5 || !lock_on_suspend {
        modified.push("lock");
    }
    if charge_limit_present && charge_limit < 100 {
        modified.push("chargeLimit");
    }

    Ok(json!({
        "profilePresent": prof_present,
        "profile": profile,
        "profiles": profiles,
        "ac": {
            "screenOffMin": ac_off,
            "suspendMin": ac_its,
            "lidAction": ac_lid,
        },
        "battery": {
            "present": bat["present"],
            "percent": bat["percent"],
            "health": bat["health"],
            "cycles": bat["cycles"],
            "status": bat["status"],
            "watts": bat["watts"],
            "timeToEmptyMin": to_empty,
            "timeToFullMin": to_full,
            "screenOffMin": bat_off,
            "suspendMin": bat_its,
            "lidAction": bat_lid,
            "chargeLimitPresent": charge_limit_present,
            "chargeLimit": charge_limit,
            "history24h": history,
        },
        "lockMin": eff_lock,
        "lockOnSuspend": lock_on_suspend,
        "modified": modified,
    }))
}

pub fn apply(opt: &V, session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    if let Some(prof) = opt["profile"].as_str().filter(|s| !s.is_empty()) {
        set_power_profile(system, prof)?;
    }

    if let Some(lim) = opt["chargeLimit"].as_u64() {
        let clamped = lim.clamp(60, 100) as u32;
        let (present, _, path_opt) = read_charge_limit();
        ensure!(
            present,
            failure(
                "tool",
                t("This laptop does not support battery charge limits")
            )
        );
        if let Some(path) = path_opt {
            fs::write(&path, format!("{clamped}\n")).map_err(|_| {
                failure(
                    "perm",
                    t("Changing the charge limit requires administrator permission"),
                )
            })?;
        }
    }

    let mut saved = read_power_json();
    let mut saved_dirty = false;
    // The service keeps it: some computers forget it when they start or wake up
    if let Some(lim) = opt["chargeLimit"].as_u64() {
        saved["chargeLimit"] = json!(lim.clamp(60, 100));
        saved["chargeOnce"] = json!(false);
        saved_dirty = true;
    }

    for sect in ["ac", "battery"] {
        if let Some(obj) = opt.get(sect).and_then(V::as_object) {
            for k in ["screenOffMin", "suspendMin", "screenOffMs", "suspendMs"] {
                if let Some(n) = obj.get(k).and_then(V::as_u64) {
                    saved[sect][k] = json!(n);
                    saved_dirty = true;
                }
            }
            if let Some(lid) = obj.get("lidAction").and_then(V::as_str)
                && matches!(lid, "suspend" | "hibernate" | "lock" | "nothing")
            {
                saved[sect]["lidAction"] = json!(lid);
                saved_dirty = true;
            }
        }
    }

    let mut lock_edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    if let Some(lm) = opt.get("lockMin").and_then(V::as_u64) {
        lock_edits.push(("Daemon", "Autolock", Some((lm > 0).to_string())));
        if lm > 0 {
            lock_edits.push(("Daemon", "Timeout", Some(lm.to_string())));
        }
    }
    if let Some(the) = opt.get("lockOnSuspend").and_then(V::as_bool) {
        saved["lockOnSuspend"] = json!(the);
        saved_dirty = true;
        lock_edits.push(("Daemon", "LockOnResume", Some(the.to_string())));
    }

    if saved_dirty {
        config::write_atomic(
            &power_json_path(),
            serde_json::to_string_pretty(&saved)?.as_bytes(),
        )?;
        hand_over(session, &saved)?;
    }
    if !lock_edits.is_empty() {
        let lock = config::config_dir().join("kscreenlockerrc");
        config::ini_patch(&lock, &lock_edits)?;
        // Notify kscreenlocker / KWin to reload kscreenlockerrc immediately.
        if let Some(bus) = session {
            if let Ok(p) = Proxy::new(
                bus,
                "org.freedesktop.ScreenSaver",
                "/ScreenSaver",
                "org.kde.screensaver",
            ) {
                let _ = p.call::<_, _, ()>("configure", &());
            }
            if let Ok(p) = Proxy::new(bus, "org.kde.KWin", "/KWin", "org.kde.KWin") {
                let _ = p.call::<_, _, ()>("reconfigure", &());
            }
        }
    }

    let mut data = read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

pub fn restore(session: Option<&Connection>, system: Option<&Connection>) -> Result<V> {
    let _ = set_power_profile(system, "balanced");
    apply(
        &json!({
            "ac": { "screenOffMin": 10, "suspendMin": 0, "lidAction": "suspend" },
            "battery": { "screenOffMin": 5, "suspendMin": 15, "lidAction": "suspend" },
            "lockMin": 5,
            "lockOnSuspend": true,
        }),
        session,
        system,
    )
}
