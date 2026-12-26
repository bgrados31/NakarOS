//! Hour, timezone, 12/24 format, first day of week, and language.
use super::*;
use std::process::Command;
use zbus::blocking::{Connection, Proxy};

fn read_zone_local() -> String {
    if let Ok(tz) = env::var("TZ")
        && !tz.is_empty()
    {
        return tz;
    }
    if let Ok(link) = fs::read_link("/etc/localtime") {
        let s = link.to_string_lossy();
        if let Some((_, tz)) = s.split_once("zoneinfo/") {
            return tz.to_string();
        }
    }
    "UTC".to_string()
}

const ZONES_BASE: &[&str] = &[
    "America/Bogota",
    "America/Mexico_City",
    "America/Lima",
    "America/Santiago",
    "America/Argentina/Buenos_Aires",
    "America/Caracas",
    "America/New_York",
    "America/Los_Angeles",
    "America/Sao_Paulo",
    "Europe/Madrid",
    "Europe/London",
    "Europe/Paris",
    "Europe/Berlin",
    "Asia/Tokyo",
    "UTC",
];

fn available_zones() -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for z in ZONES_BASE {
        set.insert((*z).to_string());
    }
    let cands = [
        env::var("TZDIR")
            .ok()
            .map(|d| PathBuf::from(d).join("zone1970.tab")),
        Some(PathBuf::from("/usr/share/zoneinfo/zone1970.tab")),
        Some(PathBuf::from("/etc/zoneinfo/zone1970.tab")),
    ];
    for p in cands.into_iter().flatten() {
        if let Ok(txt) = fs::read_to_string(p) {
            for l in txt.lines() {
                if l.starts_with('#') || l.trim().is_empty() {
                    continue;
                }
                let cols: Vec<&str> = l.split('\t').collect();
                if cols.len() >= 3 && !cols[2].trim().is_empty() {
                    set.insert(cols[2].trim().to_string());
                }
            }
            break;
        }
    }
    set.into_iter().collect()
}

pub fn datetime_read(system: Option<&Connection>) -> Result<V> {
    let mut timezone = read_zone_local();
    let mut ntp = false;
    let mut can_ntp = false;

    if let Some(bus) = system
        && let Ok(p) = Proxy::new(
            bus,
            "org.freedesktop.timedate1",
            "/org/freedesktop/timedate1",
            "org.freedesktop.timedate1",
        )
    {
        if let Ok(tz) = p.get_property::<String>("Timezone")
            && !tz.is_empty()
        {
            timezone = tz;
        }
        ntp = p.get_property::<bool>("NTP").unwrap_or(false);
        can_ntp = p.get_property::<bool>("CanNTP").unwrap_or(false);
    }

    let rc = config::config_dir().join("plasma-localerc");
    // Without a choice, what the language does: the page and the clocks work it out
    let use_24h = config::ini_get(&rc, "Formats", "use24h").map(|s| s != "false");
    let first_day: Option<u32> =
        config::ini_get(&rc, "Formats", "firstDayOfWeek").and_then(|s| s.parse().ok());
    let measurement = config::ini_get(&rc, "Formats", "LC_MEASUREMENT")
        .map(|s| {
            if s.starts_with("en_US") {
                "imperial"
            } else {
                "metric"
            }
        })
        .unwrap_or("metric");
    let date_format = config::ini_get(&rc, "Formats", "dateFormat")
        .filter(|s| matches!(s.as_str(), "long" | "short" | "iso"))
        .unwrap_or_else(|| "long".into());

    let mut modified = Vec::new();
    if use_24h.is_some() || first_day.is_some() {
        modified.push("clock");
    }
    if measurement != "metric" || date_format != "long" {
        modified.push("region");
    }

    Ok(json!({
        "timezone": timezone,
        "timezones": available_zones(),
        "ntp": ntp,
        "canNtp": can_ntp,
        "use24h": use_24h,
        "firstDayOfWeek": first_day,
        "measurement": measurement,
        "dateFormat": date_format,
        "timezoneManaged": config::fixed("localtime"),
        // NixOS decides which services run: there, the clock always sets itself
        "ntpManaged": config::es_nixos(),
        "modified": modified,
    }))
}

pub fn datetime_apply(opt: &V, system: Option<&Connection>) -> Result<V> {
    let rc = config::config_dir().join("plasma-localerc");
    let mut edits: Vec<(&str, &str, Option<String>)> = Vec::new();

    // null: as the language does
    if let Some(u24) = opt.get("use24h") {
        edits.push(("Formats", "use24h", u24.as_bool().map(|b| b.to_string())));
    }
    if let Some(fd) = opt.get("firstDayOfWeek") {
        edits.push((
            "Formats",
            "firstDayOfWeek",
            fd.as_u64().map(|d| d.clamp(1, 7).to_string()),
        ));
    }
    if let Some(ms) = opt.get("measurement").and_then(V::as_str) {
        let loc = if ms == "imperial" {
            "en_US.UTF-8"
        } else {
            "es_CO.UTF-8"
        };
        edits.push(("Formats", "LC_MEASUREMENT", Some(loc.into())));
    }
    if let Some(df) = opt.get("dateFormat").and_then(V::as_str)
        && matches!(df, "long" | "short" | "iso")
    {
        edits.push(("Formats", "dateFormat", Some(df.into())));
    }
    if !edits.is_empty() {
        config::ini_patch(&rc, &edits)?;
    }

    if let Some(tz) = opt.get("timezone").and_then(V::as_str) {
        ensure!(
            !config::fixed("localtime"),
            failure(
                "managed",
                t("The time zone is fixed in this computer's system configuration")
            )
        );
        if let Some(bus) = system {
            Proxy::new(
                bus,
                "org.freedesktop.timedate1",
                "/org/freedesktop/timedate1",
                "org.freedesktop.timedate1",
            )
            .and_then(|p| config::ask::<_, ()>(&p, "SetTimezone", &(tz, false)))
            .map_err(|_| failure("perm", t("Could not change time zone")))?;
        }
    }

    if let Some(ntp) = opt.get("ntp").and_then(V::as_bool)
        && !config::es_nixos()
        && let Some(bus) = system
    {
        Proxy::new(
            bus,
            "org.freedesktop.timedate1",
            "/org/freedesktop/timedate1",
            "org.freedesktop.timedate1",
        )
        .and_then(|p| config::ask::<_, ()>(&p, "SetNTP", &(ntp, false)))
        .map_err(|_| failure("perm", t("Could not change automatic clock sync")))?;
    }

    let mut data = datetime_read(system)?;
    data["ok"] = json!(true);
    Ok(data)
}

fn languages_of_folder() -> Vec<String> {
    let mut dirs = Vec::new();
    if let Ok(d) = env::var("NAKAR_DATA")
        && !d.is_empty()
    {
        dirs.push(PathBuf::from(d).join("languages"));
    }
    dirs.push(PathBuf::from("languages"));
    if let Ok(exe) = env::current_exe()
        && let Some(p) = exe.parent().and_then(Path::parent)
    {
        dirs.push(p.join("share/nakar/languages"));
    }
    let mut out = vec!["es_ES.UTF-8".to_string()];
    for dir in dirs {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "json")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
            {
                let code = match stem {
                    "en" => "en_US.UTF-8".to_string(),
                    "es" => "es_ES.UTF-8".to_string(),
                    "fr" => "fr_FR.UTF-8".to_string(),
                    "de" => "de_DE.UTF-8".to_string(),
                    "pt" => "pt_BR.UTF-8".to_string(), // as it is written in Brazil
                    "pt-BR" => "pt_BR.UTF-8".to_string(),
                    "it" => "it_IT.UTF-8".to_string(),
                    "id" => "id_ID.UTF-8".to_string(),
                    "ja" => "ja_JP.UTF-8".to_string(),
                    "ko" => "ko_KR.UTF-8".to_string(),
                    "nl" => "nl_NL.UTF-8".to_string(),
                    "pl" => "pl_PL.UTF-8".to_string(),
                    "ru" => "ru_RU.UTF-8".to_string(),
                    "tr" => "tr_TR.UTF-8".to_string(),
                    "uk" => "uk_UA.UTF-8".to_string(),
                    other => format!("{}.UTF-8", other.replace('-', "_")),
                };
                if !out.contains(&code) {
                    out.push(code);
                }
            }
        }
        break;
    }
    out
}

fn installed_languages() -> Vec<String> {
    let mut list = languages_of_folder();
    if let Ok(out) = Command::new("locale").arg("-a").output()
        && out.status.success()
    {
        for l in String::from_utf8_lossy(&out.stdout).lines() {
            let t = l.trim();
            if !t.is_empty()
                && !matches!(t, "C" | "POSIX" | "C.utf8" | "C.UTF-8")
                && !list.iter().any(|x| x == t)
            {
                list.push(t.to_string());
            }
        }
    }
    list.sort();
    list.dedup();
    list
}

pub fn language_read() -> Result<V> {
    let rc = config::config_dir().join("plasma-localerc");
    let current = config::ini_get(&rc, "Formats", "LANG")
        .or_else(|| env::var("LANG").ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "es_ES.UTF-8".to_string());
    let language = config::ini_get(&rc, "Translations", "LANGUAGE")
        .unwrap_or_else(|| current.split('.').next().unwrap_or("es").to_string());

    Ok(json!({
        "current": current,
        "language": language,
        "installed": installed_languages(),
        "systemManaged": config::es_nixos(),
    }))
}

pub fn language_apply(opt: &V) -> Result<V> {
    let rc = config::config_dir().join("plasma-localerc");
    let mut edits: Vec<(&str, &str, Option<String>)> = Vec::new();
    if let Some(lang) = opt["current"].as_str().filter(|s| !s.is_empty()) {
        edits.push(("Formats", "LANG", Some(lang.to_string())));
    }
    if let Some(tr) = opt["language"].as_str().filter(|s| !s.is_empty()) {
        edits.push(("Translations", "LANGUAGE", Some(tr.to_string())));
    }
    ensure!(
        !edits.is_empty(),
        failure("input", t("Missing language to apply"))
    );
    config::ini_patch(&rc, &edits)?;

    let mut data = language_read()?;
    data["ok"] = json!(true);
    data["needs"] = json!("relogin");
    Ok(data)
}

pub fn restore(system: Option<&Connection>) -> Result<V> {
    datetime_apply(
        &json!({
            "use24h": null,
            "firstDayOfWeek": null,
            "measurement": "metric",
            "dateFormat": "long",
        }),
        system,
    )
}
