//! Care of the battery: how worn it is, the charge it stops at and the power profile for each source.
//! What was chosen lives in `power.json`, like the rest of the power settings, and the limit in the battery itself (`charge_control_end_threshold`):
//! some firmware forgets it when it starts or wakes up, so it is looked at whenever UPower speaks and written again if it differs.
use super::*;

#[derive(Default)]
pub(super) struct Care {
    pub(super) topic: Topic,
    writing: Mutex<()>,
}

/// The battery, preferring one that can stop charging, and the file with its limit.
fn supply() -> Option<(PathBuf, Option<PathBuf>)> {
    let room = env::var_os("NAKAR_POWER_SUPPLY_DIR")
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/sys/class/power_supply".into());
    let mut all: Vec<_> = fs::read_dir(room)
        .ok()?
        .flatten()
        .map(|e| e.path())
        // A mouse has one too: only the computer's are of the "System"
        .filter(|p| said(p, "type").as_deref() == Some("Battery"))
        .filter(|p| said(p, "scope").as_deref() != Some("Device"))
        .collect();
    all.sort();
    let limit = |p: &PathBuf| {
        ["charge_control_end_threshold", "charge_stop_threshold"]
            .map(|f| p.join(f))
            .into_iter()
            .find(|f| f.exists())
    };
    let one = all.iter().find(|p| limit(p).is_some()).or(all.first())?;
    Some((one.clone(), limit(one)))
}
fn said(dir: &std::path::Path, what: &str) -> Option<String> {
    Some(fs::read_to_string(dir.join(what)).ok()?.trim().to_owned())
}
fn number(dir: &std::path::Path, what: &[&str]) -> Option<f64> {
    what.iter().find_map(|w| said(dir, w)?.parse().ok())
}

fn chosen() -> Json {
    fs::read(power::power_path())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .filter(Json::is_object)
        .unwrap_or_else(|| json!({}))
}
fn profile(c: &Json, source: &str) -> String {
    let own = c[source]["profile"].as_str().filter(|p| NAMES.contains(p));
    own.unwrap_or(if source == "ac" { "balanced" } else { "saver" })
        .into()
}
const NAMES: [&str; 3] = ["saver", "balanced", "performance"];

impl Care {
    /// Looks at the battery, puts its limit back if it lost it and tells whoever is listening.
    pub(super) fn refresh(&self) {
        let _one = self.writing.lock().unwrap();
        let c = chosen();
        let auto = json!({"on": c["autoProfile"] == true, "ac": profile(&c, "ac"), "battery": profile(&c, "battery")});
        let Some((dir, file)) = supply() else {
            return self.topic.publish(json!({"present": false, "auto": auto}));
        };
        let now = || {
            said(
                file.as_ref()?.parent()?,
                file.as_ref()?.file_name()?.to_str()?,
            )?
            .parse::<u64>()
            .ok()
        };
        let mine = c["chargeLimit"].as_u64().map(|l| l.clamp(50, 100));
        let once = c["chargeOnce"] == true;
        if let (Some(f), Some(limit)) = (&file, mine) {
            let target = if once { 100 } else { limit };
            if now() != Some(target) {
                let _ = fs::write(f, format!("{target}\n"));
            }
        }
        let full = number(&dir, &["energy_full", "charge_full"]);
        let new = number(&dir, &["energy_full_design", "charge_full_design"]).filter(|n| *n > 0.);
        let current = now().unwrap_or(100);
        self.topic.publish(json!({
            "present": true,
            "health": full.zip(new).map(|(f, n)| (f / n * 100.).clamp(0., 100.).round()),
            "cycles": number(&dir, &["cycle_count"]).filter(|n| *n > 0.),
            "canLimit": file.as_ref().is_some_and(|f| fs::OpenOptions::new().write(true).open(f).is_ok()),
            "limit": mine.unwrap_or(current),
            "stops": current,
            "once": once && mine.is_some_and(|l| l < 100),
            "auto": auto,
        }));
    }
    /// The charger went in or out: a full charge that was for once ends, and each source has its profile.
    pub(super) fn turned(&self, system: Option<&Connection>, on_battery: bool) {
        let c = chosen();
        if on_battery && c["chargeOnce"] == true {
            let _ = self.write(|c| c["chargeOnce"] = json!(false));
        }
        if c["autoProfile"] == true {
            use_profile(
                system,
                &profile(&c, if on_battery { "battery" } else { "ac" }),
            );
        }
        self.refresh();
    }
    fn write(&self, change: impl FnOnce(&mut Json)) -> Result<()> {
        let _one = self.writing.lock().unwrap();
        let (path, mut c) = (power::power_path(), chosen());
        change(&mut c);
        fs::create_dir_all(path.parent().ok_or("path")?)?;
        let new = path.with_extension("new");
        fs::write(&new, serde_json::to_vec_pretty(&c)?)?;
        Ok(fs::rename(new, path)?)
    }
    pub(super) fn call(&self, system: Option<&Connection>, name: &str, a: &Json) -> Result<()> {
        let on = || a["on"].as_bool().ok_or("state");
        match name {
            "care.limit" => {
                let limit = a["value"]
                    .as_u64()
                    .filter(|l| (50..=100).contains(l))
                    .ok_or("limit")?;
                self.write(|c| {
                    c["chargeLimit"] = json!(limit);
                    c["chargeOnce"] = json!(false);
                })?
            }
            "care.once" => {
                let on = on()?;
                self.write(|c| c["chargeOnce"] = json!(on))?
            }
            "care.auto" => {
                let on = on()?;
                self.write(|c| c["autoProfile"] = json!(on))?
            }
            "care.profile" => {
                let source = a["source"]
                    .as_str()
                    .filter(|s| ["ac", "battery"].contains(s))
                    .ok_or("source")?;
                let what = a["profile"]
                    .as_str()
                    .filter(|p| NAMES.contains(p))
                    .ok_or("profile")?;
                self.write(|c| {
                    if !c[source].is_object() {
                        c[source] = json!({});
                    }
                    c[source]["profile"] = json!(what)
                })?
            }
            _ => return Err("method".into()),
        }
        if name != "care.limit" && name != "care.once" && chosen()["autoProfile"] == true {
            let on_battery = system.is_some_and(|b| power::read_upower(b).0);
            use_profile(
                system,
                &profile(&chosen(), if on_battery { "battery" } else { "ac" }),
            );
        }
        self.refresh();
        Ok(())
    }
}

fn use_profile(system: Option<&Connection>, profile: &str) {
    let Some(bus) = system else { return };
    let named = if profile == "saver" {
        "power-saver"
    } else {
        profile
    };
    for name in [
        "org.freedesktop.UPower.PowerProfiles",
        "net.hadess.PowerProfiles",
    ] {
        let path = format!("/{}", name.replace('.', "/"));
        if let Ok(p) = Proxy::new(bus, name, path, name)
            && p.set_property("ActiveProfile", named).is_ok()
        {
            return;
        }
    }
}
