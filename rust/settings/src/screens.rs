//! Displays and night light via `kscreen-doctor -j` and KWin D-Bus, with detached rollback (setsid) after 15 s.
use super::*;
use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    thread,
    time::Duration,
};
use zbus::blocking::{Connection, Proxy};

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\x1b' && it.peek() == Some(&'[') {
            it.next();
            for ch in it.by_ref() {
                if ch.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn kscreen_bin() -> String {
    env::var("NAKAR_KSCREEN_DOCTOR")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "kscreen-doctor".to_string())
}

/// Since Plasma 6.5 the hours live apart from KWin, in the file of whoever keeps them (`knighttimed`)
fn hours_path() -> PathBuf {
    config::config_dir().join("knighttimerc")
}

fn read_nightlight(session: Option<&Connection>) -> V {
    let kwin = config::config_dir().join("kwinrc");
    let hours = hours_path();
    let cfg_on = config::ini_get(&kwin, "NightColor", "Active").is_some_and(|s| s == "true");
    // The one that was chosen: what KWin says is the one of this moment, so by day it is none
    let temp: u32 = config::ini_get(&kwin, "NightColor", "NightTemperature")
        .and_then(|s| s.parse().ok())
        .unwrap_or(4500);
    let mode = if config::ini_get(&kwin, "NightColor", "Mode").as_deref() == Some("Constant") {
        "always"
    } else if config::ini_get(&hours, "General", "Source").as_deref() == Some("Location") {
        "location"
    } else {
        "schedule"
    };
    let hour = |key, default: &str| {
        config::ini_get(&hours, "Times", key)
            .and_then(|s| s.get(..5).filter(|h| validate_hhmm(h)).map(str::to_owned))
            .unwrap_or_else(|| default.into())
    };
    let (from, to) = (hour("SunsetStart", "20:00"), hour("SunriseStart", "07:00"));

    let Some(bus) = session else {
        return json!({
            "present": false, "on": cfg_on, "temperature": temp,
            "mode": mode, "from": from, "to": to,
        });
    };
    let res = (|| -> Result<V> {
        let p = Proxy::new(
            bus,
            "org.kde.KWin",
            "/org/kde/KWin/NightLight",
            "org.kde.KWin.NightLight",
        )?;
        let present: bool = p.get_property("available")?;
        let on: bool = p.get_property("enabled").unwrap_or(cfg_on);
        Ok(json!({
            "present": present, "on": on, "temperature": temp,
            "mode": mode, "from": from, "to": to,
        }))
    })();
    res.unwrap_or_else(|_| {
        json!({
            "present": false, "on": cfg_on, "temperature": temp,
            "mode": mode, "from": from, "to": to,
        })
    })
}

fn validate_hhmm(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b.iter()
            .enumerate()
            .all(|(i, x)| i == 2 || x.is_ascii_digit())
        && &s[..2] < "24"
        && &s[3..] < "60"
}

fn backlight_dir() -> PathBuf {
    env::var_os("NAKAR_BACKLIGHT_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/sys/class/backlight"))
}

pub fn read_brightness() -> V {
    let dir = backlight_dir();
    let Ok(rd) = fs::read_dir(&dir) else {
        return json!({"present": false, "percent": 100});
    };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for dev in entries {
        let Ok(max_s) = fs::read_to_string(dev.join("max_brightness")) else {
            continue;
        };
        let Ok(cur_s) = fs::read_to_string(dev.join("brightness")) else {
            continue;
        };
        let max: u64 = max_s.trim().parse().unwrap_or(0);
        let cur: u64 = cur_s.trim().parse().unwrap_or(0);
        if max == 0 {
            continue;
        }
        let pct = ((cur as f64 / max as f64) * 100.0)
            .round()
            .clamp(1.0, 100.0) as u32;
        let name = dev
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        return json!({
            "present": true,
            "device": name,
            "percent": pct,
            "value": cur,
            "max": max,
        });
    }
    json!({"present": false, "percent": 100})
}

pub fn brightness_apply(opt: &V, system: Option<&Connection>) -> Result<V> {
    let pct = opt["percent"]
        .as_u64()
        .ok_or_else(|| failure("input", t("Specify brightness percentage (1–100)")))?
        .clamp(1, 100);
    let info = read_brightness();
    ensure!(
        info["present"] == true,
        failure(
            "tool",
            t("This display does not support system brightness control")
        )
    );
    let dev = info["device"].as_str().unwrap_or("");
    let max = info["max"].as_u64().unwrap_or(100);
    let raw = ((pct as f64 / 100.0) * (max as f64))
        .round()
        .clamp(1.0, max as f64) as u32;

    if env::var_os("NAKAR_BACKLIGHT_DIR").is_some_and(|s| !s.is_empty()) {
        let p = backlight_dir().join(dev).join("brightness");
        config::write_atomic(&p, format!("{raw}\n").as_bytes())?;
    } else if let Some(bus) = system {
        let p = Proxy::new(
            bus,
            "org.freedesktop.login1",
            "/org/freedesktop/login1/session/auto",
            "org.freedesktop.login1.Session",
        )?;
        p.call::<_, _, ()>("SetBrightness", &("backlight", dev, raw))
            .map_err(|_| failure("perm", t("Could not change screen brightness")))?;
    } else {
        bail!(failure("perm", t("Brightness service is not available")));
    }

    let mut out = read_brightness();
    out["ok"] = json!(true);
    Ok(out)
}

/// How the screen would look, without saving anything. KWin takes it back by itself after a while.
pub fn lighting_preview(opt: &V, session: Option<&Connection>) -> Result<V> {
    if let Some(bus) = session {
        let p = Proxy::new(
            bus,
            "org.kde.KWin",
            "/org/kde/KWin/NightLight",
            "org.kde.KWin.NightLight",
        )?;
        let _ = match opt["temperature"].as_u64() {
            Some(t) => p.call::<_, _, ()>("preview", &(t.clamp(1700, 6500) as u32)),
            None => p.call::<_, _, ()>("stopPreview", &()),
        };
    }
    Ok(json!({"ok": true}))
}

pub fn lighting_apply(opt: &V, session: Option<&Connection>) -> Result<V> {
    let (kwin, hours) = (config::config_dir().join("kwinrc"), hours_path());
    let mut edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    let mut times: Vec<(&str, &str, Option<String>)> = Vec::new();
    // Turned on without having chosen when: the hours that are shown
    let mut opt = opt.clone();
    if opt["on"] == true
        && opt["mode"].is_null()
        && config::ini_get(&kwin, "NightColor", "Mode").as_deref() != Some("Constant")
        && config::ini_get(&hours, "General", "Source").is_none()
    {
        opt["mode"] = json!("schedule");
        for (key, default) in [("from", "20:00"), ("to", "07:00")] {
            if opt[key].is_null() {
                opt[key] = json!(default);
            }
        }
    }
    let opt = &opt;
    if let Some(on) = opt["on"].as_bool() {
        edits.push(("NightColor", "Active", Some(on.to_string())));
    }
    if let Some(t) = opt["temperature"].as_u64() {
        edits.push((
            "NightColor",
            "NightTemperature",
            Some(t.clamp(1700, 6500).to_string()),
        ));
    }
    if let Some(mode) = opt["mode"].as_str() {
        let m = if mode == "always" {
            "Constant"
        } else {
            let source = if mode == "location" {
                "Location"
            } else {
                "Times"
            };
            times.push(("General", "Source", Some(source.into())));
            "DarkLight"
        };
        edits.push(("NightColor", "Mode", Some(m.into())));
    }
    if let Some(from) = opt["from"].as_str() {
        ensure!(
            validate_hhmm(from),
            failure("input", t("Invalid start time (HH:MM)"))
        );
        times.push(("Times", "SunsetStart", Some(format!("{from}:00"))));
    }
    if let Some(to) = opt["to"].as_str() {
        ensure!(
            validate_hhmm(to),
            failure("input", t("Invalid end time (HH:MM)"))
        );
        times.push(("Times", "SunriseStart", Some(format!("{to}:00"))));
    }
    ensure!(
        !edits.is_empty() || !times.is_empty(),
        failure("input", t("No night light changes"))
    );
    config::ini_tell(session, &hours, &times)?;
    config::ini_tell(session, &kwin, &edits)?;

    let mut data = read(session)?;
    data["ok"] = json!(true);
    Ok(data)
}

fn rotation_to_degrees(r: u64) -> u64 {
    match r {
        2 => 90,
        4 => 180,
        8 => 270,
        _ => 0,
    }
}

fn degrees_to_kscreen(g: u64) -> &'static str {
    match g {
        90 => "left",
        180 => "inverted",
        270 => "right",
        _ => "none",
    }
}

fn read_edid_name(output_name: &str) -> Option<String> {
    let drm = Path::new("/sys/class/drm");
    let rd = fs::read_dir(drm).ok()?;
    let suffix = format!("-{output_name}");
    for e in rd.flatten() {
        let fname = e.file_name().to_string_lossy().into_owned();
        if !fname.ends_with(&suffix) {
            continue;
        }
        let Ok(bytes) = fs::read(e.path().join("edid")) else {
            continue;
        };
        if bytes.len() < 128 {
            continue;
        }
        for desc in bytes[54..126].as_chunks::<18>().0 {
            if desc[0] == 0 && desc[1] == 0 && desc[2] == 0 && desc[3] == 0xFC {
                let s = String::from_utf8_lossy(&desc[5..18])
                    .trim_matches(|c: char| c.is_whitespace() || c == '\0')
                    .to_string();
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
    }
    None
}

pub fn read(session: Option<&Connection>) -> Result<V> {
    let nightlight = read_nightlight(session);
    let brightness = read_brightness();
    let out = Command::new(kscreen_bin()).arg("-j").output();
    let Ok(output) = out else {
        return Ok(json!({
            "present": false,
            "outputs": [],
            "nightlight": nightlight,
            "brightness": brightness,
            "pendingConfirm": pending().is_some(),
            "modified": if nightlight["on"] == true { json!(["nightlight"]) } else { json!([]) },
        }));
    };
    if !output.status.success() {
        return Ok(json!({
            "present": false,
            "outputs": [],
            "nightlight": nightlight,
            "brightness": brightness,
            "pendingConfirm": pending().is_some(),
            "modified": if nightlight["on"] == true { json!(["nightlight"]) } else { json!([]) },
        }));
    }
    let clean = strip_ansi(&String::from_utf8_lossy(&output.stdout));
    let raw: V = serde_json::from_str(clean.trim()).unwrap_or_else(|_| json!({"outputs": []}));

    let mut outputs = Vec::new();
    for o in raw["outputs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["connected"] != false)
    {
        let cur_mode = o["currentModeId"].as_str().unwrap_or("");
        let pref_modes: Vec<&str> = o["preferredModes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(V::as_str)
            .collect();
        let mut modes = Vec::new();
        for m in o["modes"].as_array().into_iter().flatten() {
            let id = m["id"].as_str().unwrap_or("");
            modes.push(json!({
                "id": id,
                "w": m["size"]["width"].as_u64().unwrap_or(0),
                "h": m["size"]["height"].as_u64().unwrap_or(0),
                "hz": m["refreshRate"].as_f64().unwrap_or(60.0),
                "current": id == cur_mode,
                "preferred": pref_modes.contains(&id),
            }));
        }
        let out_name = o["name"].as_str().unwrap_or("");
        let brand = o["manufacturer"].as_str().unwrap_or("").to_string();
        let mut model = o["model"].as_str().unwrap_or("").to_string();
        if brand.is_empty()
            && model.is_empty()
            && let Some(edid) = read_edid_name(out_name)
        {
            model = edid;
        }
        outputs.push(json!({
            "id": o["id"],
            "name": out_name,
            "brand": brand,
            "model": model,
            "widthMm": o["sizeMM"]["width"].as_u64().unwrap_or(0),
            "heightMm": o["sizeMM"]["height"].as_u64().unwrap_or(0),
            "x": o["pos"]["x"].as_i64().unwrap_or(0),
            "y": o["pos"]["y"].as_i64().unwrap_or(0),
            "scale": o["scale"].as_f64().unwrap_or(1.0),
            "rotation": rotation_to_degrees(o["rotation"].as_u64().unwrap_or(1)),
            "enabled": o["enabled"].as_bool().unwrap_or(false),
            "primary": o["priority"].as_u64() == Some(1),
            // Shows the same as another: it has no place of its own
            "mirrors": o["replicationSource"].as_u64().is_some_and(|r| r > 0),
            "currentModeId": cur_mode,
            "hdr": o["hdr"].as_bool(),
            "vrr": o["vrrPolicy"],
            "modes": modes,
        }));
    }

    let mut modified = Vec::new();
    if outputs.iter().any(|o| {
        (o["scale"].as_f64().unwrap_or(1.0) - 1.0).abs() > 0.01
            || o["rotation"].as_u64().unwrap_or(0) != 0
    }) {
        modified.push("outputs");
    }
    if nightlight["on"] == true || nightlight["temperature"].as_u64().unwrap_or(4500) != 4500 {
        modified.push("nightlight");
    }

    Ok(json!({
        "present": !outputs.is_empty(),
        "outputs": outputs,
        "nightlight": nightlight,
        "brightness": brightness,
        "gpu": system::graphics_info(None),
        "pendingConfirm": pending().is_some(),
        "modified": modified,
    }))
}

fn pending_path() -> PathBuf {
    config::state_dir().join("nakar/settings-screens-prev.json")
}

/// How long a change can take to revert: after this, nobody is waiting for it.
const EXPIRES: Duration = Duration::from_secs(75);

fn now_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos())
}

fn snapshot() -> Option<V> {
    serde_json::from_str(&fs::read_to_string(pending_path()).ok()?).ok()
}

fn expired(snap: &V) -> bool {
    let t = snap["token"].as_str().and_then(|t| t.parse::<u128>().ok());
    t.is_none_or(|t| now_nanos().abs_diff(t) > EXPIRES.as_nanos())
}

/// The change still awaiting confirmation.
fn pending() -> Option<V> {
    snapshot().filter(|s| !expired(s))
}

/// On session start: any unconfirmed change (power loss, blank screen) is reverted.
pub fn recover() {
    let Some(snap) = snapshot().filter(expired) else {
        return;
    };
    if snap["noRevert"] == true {
        let _ = fs::remove_file(pending_path());
    } else {
        let _ = restore_if_matches("");
    }
}

fn args_to_outputs(outputs: &[V]) -> Vec<String> {
    let mut args = Vec::new();
    let mut after = 2;
    for o in outputs {
        let Some(name) = o["name"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        if let Some(en) = o["enabled"].as_bool() {
            args.push(format!(
                "output.{name}.{}",
                if en { "enable" } else { "disable" }
            ));
            if !en {
                continue;
            }
        }
        if let Some(mode) = o["mode"].as_str().or_else(|| o["currentModeId"].as_str())
            && !mode.is_empty()
        {
            args.push(format!("output.{name}.mode.{mode}"));
        }
        if let Some(sc) = o["scale"].as_f64().filter(|s| *s >= 0.5 && *s <= 4.0) {
            args.push(format!("output.{name}.scale.{sc:.2}"));
        }
        if o["mirrors"] != true
            && let (Some(x), Some(y)) = (o["x"].as_i64(), o["y"].as_i64())
        {
            args.push(format!("output.{name}.position.{x},{y}"));
        }
        if let Some(rot) = o["rotation"].as_u64() {
            args.push(format!(
                "output.{name}.rotation.{}",
                degrees_to_kscreen(rot)
            ));
        }
        // All of them: with only the first one said, KWin takes that place from it
        if o["primary"].is_boolean() {
            args.push(format!(
                "output.{name}.priority.{}",
                if o["primary"] == true { 1 } else { after }
            ));
            after += u32::from(o["primary"] != true);
        }
        if let Some(hdr) = o["hdr"].as_bool() {
            args.push(format!(
                "output.{name}.hdr.{}",
                if hdr { "enable" } else { "disable" }
            ));
        }
        if let Some(vrr) = o["vrr"].as_str()
            && matches!(vrr, "never" | "always" | "automatic")
        {
            args.push(format!("output.{name}.vrr.{vrr}"));
        }
    }
    args
}

fn execute_kscreen(args: &[String]) -> Result<()> {
    if args.is_empty() {
        return Ok(());
    }
    let st = Command::new(kscreen_bin())
        .args(args)
        .output()
        .map_err(|_| failure("tool", t("kscreen-doctor not found")))?;
    if !st.status.success() {
        let err = String::from_utf8_lossy(&st.stderr);
        bail!(failure(
            "apply",
            nakar_language::tr!(
                "Couldn't apply the display settings: {why}",
                why = err.trim()
            )
        ));
    }
    Ok(())
}

/// Checks that at least one display stays enabled after applying the changes.
fn any_left_on(current: &[V], changes: &[V]) -> bool {
    let mut state: std::collections::HashMap<String, bool> = current
        .iter()
        .filter_map(|o| {
            Some((
                o["name"].as_str()?.to_string(),
                o["enabled"].as_bool().unwrap_or(false),
            ))
        })
        .collect();
    for c in changes {
        if let Some(name) = c["name"].as_str() {
            let en = c["enabled"].as_bool().unwrap_or(true);
            state.insert(name.to_string(), en);
        }
    }
    state.values().any(|&v| v)
}

pub fn apply(opt: &V, session: Option<&Connection>) -> Result<V> {
    let prev = read(session)?;
    let outputs = opt["outputs"]
        .as_array()
        .ok_or_else(|| failure("input", t("Missing display list in “outputs”")))?;
    let args = args_to_outputs(outputs);
    ensure!(!args.is_empty(), failure("input", t("No changes to apply")));

    let current = prev["outputs"].as_array().map_or(&[][..], Vec::as_slice);
    ensure!(
        any_left_on(current, outputs),
        failure("input", t("Cannot turn off all displays"))
    );

    // If an unconfirmed change already exists, keep the ORIGINAL snapshot (last confirmed).
    let prev_outputs = if let Some(existing) = pending()
        && existing["outputs"].is_array()
    {
        existing["outputs"].clone()
    } else {
        prev["outputs"].clone()
    };

    let token = now_nanos().to_string();
    let snap =
        json!({"token": token, "outputs": prev_outputs, "noRevert": opt["noRevert"] == true});
    config::write_atomic(&pending_path(), snap.to_string().as_bytes())?;

    execute_kscreen(&args)?;

    let wait_sec = opt["timeoutSec"].as_u64().unwrap_or(15).clamp(1, 60);
    if opt["noRevert"] != true
        && let Ok(exe) = env::current_exe()
    {
        // Detached process via setsid: reverts even if the app closes or crashes.
        let mut cmd = Command::new(exe);
        cmd.args([
            "settings",
            "screens",
            "_wait-revert",
            &token,
            &wait_sec.to_string(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
        unsafe {
            cmd.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        let _ = cmd.spawn();
    }

    Ok(json!({
        "ok": true,
        "confirmTimeout": wait_sec,
        "outputs": read(session)?["outputs"],
    }))
}

pub fn wait_revert(token: &str, secs: u64) -> Result<V> {
    for _ in 0..secs.clamp(1, 60) * 10 {
        if !pending_path().exists() {
            return Ok(json!({"ok": true}));
        }
        thread::sleep(Duration::from_millis(100));
    }
    let _ = restore_if_matches(token);
    Ok(json!({"ok": true}))
}

fn restore_if_matches(token: &str) -> Result<bool> {
    let p = pending_path();
    let Ok(data) = fs::read_to_string(&p) else {
        return Ok(false);
    };
    let Ok(snap) = serde_json::from_str::<V>(&data) else {
        return Ok(false);
    };
    if !token.is_empty() && snap["token"].as_str() != Some(token) {
        return Ok(false);
    }
    let _ = fs::remove_file(&p);
    if let Some(outputs) = snap["outputs"].as_array() {
        let args = args_to_outputs(outputs);
        execute_kscreen(&args)?;
        return Ok(true);
    }
    Ok(false)
}

pub fn confirm() -> Result<V> {
    let p = pending_path();
    let existed = p.exists();
    if existed {
        fs::remove_file(&p)?;
    }
    Ok(json!({"ok": true, "confirmed": existed}))
}

pub fn undo(session: Option<&Connection>) -> Result<V> {
    let restored = restore_if_matches("")?;
    Ok(json!({
        "ok": true,
        "restored": restored,
        "outputs": read(session)?["outputs"],
    }))
}

pub fn restore(session: Option<&Connection>) -> Result<V> {
    let _ = lighting_apply(
        &json!({"on": false, "temperature": 4500, "mode": "schedule", "from": "20:00", "to": "07:00"}),
        session,
    );
    let cur = read(session)?;
    if let Some(arr) = cur["outputs"].as_array()
        && !arr.is_empty()
    {
        let mut x = 0i64;
        let reset: Vec<V> = arr
            .iter()
            .enumerate()
            .map(|(i, o)| {
                let pref = o["modes"].as_array().and_then(|ms| {
                    ms.iter()
                        .find(|m| m["preferred"] == true)
                        .or_else(|| ms.first())
                });
                let mode_id = pref
                    .and_then(|m| m["id"].as_str())
                    .or_else(|| o["currentModeId"].as_str())
                    .unwrap_or("");
                let w = pref.and_then(|m| m["w"].as_i64()).unwrap_or(1920);
                let out = json!({
                    "name": o["name"],
                    "enabled": true,
                    "mode": mode_id,
                    "scale": 1.0,
                    "rotation": 0,
                    "x": x,
                    "y": 0,
                    "primary": i == 0,
                });
                x += w;
                out
            })
            .collect();
        let _ = apply(&json!({"outputs": reset, "noRevert": true}), session);
    }
    let mut data = read(session)?;
    data["ok"] = json!(true);
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_screen_with_its_turn() {
        let said = args_to_outputs(&[
            json!({"name": "A", "enabled": true, "primary": false, "x": 0, "y": 1080}),
            json!({"name": "B", "enabled": true, "primary": true, "x": 300, "y": 0}),
            json!({"name": "C", "enabled": false, "primary": false, "x": 9, "y": 9}),
            json!({"name": "D", "enabled": true, "primary": false, "mirrors": true, "x": 300, "y": 0}),
        ]).join(" ");
        assert_eq!(
            said,
            "output.A.enable output.A.position.0,1080 output.A.priority.2 output.B.enable output.B.position.300,0 output.B.priority.1 \
            output.C.disable output.D.enable output.D.priority.3"
        );
    }
}
