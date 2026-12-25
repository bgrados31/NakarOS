//! Current weather: `nakar sky now | search CITY | place JSON | live CITY | remove`.
//!
//! Connects to nothing until a place is chosen. Once chosen, queries Open-Meteo (free, no account, CC BY 4.0 data) and sends only
//! that city's coordinates, never the computer's.
use anyhow::{Context, Result, bail, ensure};
use nakar_language::{locale, t};
use serde_json::{Value as V, json};
use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

/// Seconds the last query stays fresh, and how long it is still shown without internet
const FRESH: u64 = 25 * 60;
const EXPIRES: u64 = 6 * 3600;

pub fn main(args: &[String]) -> i32 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match a.as_slice() {
        ["now"] => now(false),
        ["now", "--fresh"] => now(true),
        ["search", text @ ..] if !text.is_empty() => {
            search(&text.join(" ")).map(|l| json!({"ok": true, "places": l}))
        }
        ["place", j] => serde_json::from_str(j)
            .context(t("That place isn’t valid"))
            .and_then(|s| choose(&s)),
        ["live", text @ ..] if !text.is_empty() => in_words(&text.join(" ")).and_then(|l| {
            choose(
                its_own(&l, &timezone())
                    .context(t("I can’t find that city. Try typing its full name"))?,
            )
        }),
        ["remove"] => remove(),
        _ => {
            eprintln!(
                "Usage: nakar sky now [--fresh] | search CITY | place JSON | live CITY | remove"
            );
            return 2;
        }
    };
    match done {
        Ok(v) => {
            println!("{v}");
            0
        }
        Err(e) => {
            eprintln!("{e:#}");
            1
        }
    }
}

fn folder(variable: &str, yes_or_no: &str) -> Result<PathBuf> {
    Ok(env::var_os(variable)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|h| h.join(yes_or_no)))
        .context(t("Home folder not found"))?
        .join("nakar/sky.json"))
}
fn setting() -> Result<PathBuf> {
    folder("XDG_CONFIG_HOME", ".config")
}
fn saved() -> Result<PathBuf> {
    folder("XDG_STATE_HOME", ".local/state")
}
fn reads(p: PathBuf) -> V {
    fs::read(p)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(V::Null)
}
fn writes(p: PathBuf, v: &V) -> Result<()> {
    let d = p.parent().context("folder")?;
    fs::create_dir_all(d)?;
    let mut f = tempfile::NamedTempFile::new_in(d)?;
    writeln!(f, "{v}")?;
    f.persist(p)?;
    Ok(())
}
fn clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn asks(url: &str, data: &[(&str, &str)]) -> Result<V> {
    let mut c = Command::new("curl");
    c.args(["-sfG", "--proto", "=https", "--max-time", "12"])
        .args(["--max-filesize", "400000"]);
    for (k, v) in data {
        c.args(["--data-urlencode", &format!("{k}={v}")]);
    }
    let r = c
        .arg(url)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()?;
    ensure!(
        r.status.success(),
        t("Couldn’t check the weather. Check your connection")
    );
    serde_json::from_slice(&r.stdout)
        .context(t("Couldn’t check the weather. Check your connection"))
}

pub fn search(text: &str) -> Result<Vec<V>> {
    let text = text.trim();
    ensure!(
        (2..=80).contains(&text.chars().count()),
        t("Type the name of a city")
    );
    // "La Paz, Bolivia": search for the city and keep the one in that place
    let (city, place) = text.split_once(',').unwrap_or((text, ""));
    let place = place.trim().to_lowercase();
    let v = asks(
        "https://geocoding-api.open-meteo.com/v1/search",
        &[
            ("name", city.trim()),
            ("count", if place.is_empty() { "8" } else { "40" }),
            ("language", &locale()),
        ],
    )?;
    Ok(v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let zone: Vec<&str> = [r["admin1"].as_str(), r["country"].as_str()]
                .into_iter()
                .flatten()
                .filter(|z| Some(*z) != r["name"].as_str())
                .collect();
            Some(
                json!({"name": r["name"].as_str()?, "zone": zone.join(", "),
                        "lat": r["latitude"].as_f64()?, "lon": r["longitude"].as_f64()?,
                        "country": r["country_code"], "timezone": r["timezone"], "people": r["population"]}),
            )
        })
        .filter(|s| place.is_empty() || s["zone"].as_str().unwrap_or("").to_lowercase().contains(&place))
        .take(8)
        .collect())
}

/// Spoken aloud there are no commas: "La Paz Bolivia" is also tried as "La Paz, Bolivia".
fn in_words(text: &str) -> Result<Vec<V>> {
    let text = text.trim();
    let l = search(text)?;
    if !l.is_empty() || text.contains(',') {
        return Ok(l);
    }
    for (i, _) in text.rmatch_indices(' ').take(3) {
        let l = search(&format!("{},{}", &text[..i], &text[i..]))?;
        if !l.is_empty() {
            return Ok(l);
        }
    }
    Ok(vec![])
}

fn timezone() -> String {
    fs::canonicalize("/etc/localtime")
        .ok()
        .and_then(|p| {
            let s = p.to_string_lossy().into_owned();
            s.split_once("zoneinfo/").map(|(_, z)| z.to_string())
        })
        .unwrap_or_default()
}
/// There are many La Paz cities: the most populous wins, weighting those in this computer's time zone 5x. Nako says which one was picked.
fn its_own<'a>(l: &'a [V], timezone: &str) -> Option<&'a V> {
    l.iter().rev().max_by_key(|s| {
        let near = !timezone.is_empty() && s["timezone"] == timezone;
        s["people"].as_u64().unwrap_or(0) * if near { 5 } else { 1 }
    })
}

/// Only what is needed is stored, with coordinates rounded to two decimals: the city's.
fn choose(s: &V) -> Result<V> {
    let (Some(n), Some(lat), Some(lon)) =
        (s["name"].as_str(), s["lat"].as_f64(), s["lon"].as_f64())
    else {
        bail!(t("That place isn’t valid"));
    };
    ensure!(
        n.chars().count() <= 100 && lat.abs() <= 90.0 && lon.abs() <= 180.0,
        t("That place isn’t valid")
    );
    let short = |x: f64| (x * 100.0).round() / 100.0;
    let before = reads(setting()?);
    // Outside three countries, degrees Celsius
    let unit = match (s["unit"].as_str(), before["unit"].as_str()) {
        (Some(u @ ("c" | "f")), _) | (None, Some(u @ ("c" | "f"))) => u,
        _ if matches!(s["country"].as_str(), Some("US" | "LR" | "KY")) => "f",
        _ => "c",
    };
    let l = json!({"name": n, "zone": s["zone"].as_str().unwrap_or(""),
                   "lat": short(lat), "lon": short(lon), "unit": unit});
    writes(setting()?, &l)?;
    notifies();
    Ok(json!({"ok": true, "place": l}))
}
fn remove() -> Result<V> {
    for p in [setting()?, saved()?] {
        if p.exists() {
            fs::remove_file(p)?;
        }
    }
    notifies();
    Ok(json!({"ok": true}))
}
fn notifies() {
    if let Some(n) = env::var_os("NAKAR_BIN")
        .map(Into::into)
        .or_else(|| env::current_exe().ok())
    {
        let _ = Command::new(n)
            .args(["desktop", "sky"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn now(ya: bool) -> Result<V> {
    let l = reads(setting()?);
    let (Some(lat), Some(lon)) = (l["lat"].as_f64(), l["lon"].as_f64()) else {
        return Ok(json!({"place": null}));
    };
    let before = reads(saved()?);
    let age = clock().saturating_sub(before["when"].as_u64().unwrap_or(0));
    let same = before["place"] == l;
    if same && age < FRESH && !ya {
        return Ok(before);
    }
    let f = l["unit"] == "f";
    let r = asks(
        "https://api.open-meteo.com/v1/forecast",
        &[
            ("latitude", &lat.to_string()),
            ("longitude", &lon.to_string()),
            ("current", "temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m,relative_humidity_2m,dew_point_2m,precipitation,cloud_cover,pressure_msl,wind_direction_10m,wind_gusts_10m,visibility,uv_index"),
            ("hourly", "temperature_2m,precipitation_probability,weather_code,is_day,cloud_cover"),
            ("daily", "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,precipitation_sum,uv_index_max,sunrise,sunset"),
            ("forecast_hours", "24"),
            ("forecast_days", "6"),
            ("timezone", "auto"),
            ("timeformat", "unixtime"),
            ("temperature_unit", if f { "fahrenheit" } else { "celsius" }),
        ],
    )
    .and_then(|v| count(&v).context(t("Couldn’t check the weather. Check your connection")));
    match r {
        Ok(mut v) => {
            v["place"] = l;
            v["when"] = json!(clock());
            writes(saved()?, &v)?;
            Ok(v)
        }
        // Offline, show the last known weather and say so
        Err(_) if same && age < EXPIRES => {
            let mut v = before;
            v["old"] = json!(true);
            Ok(v)
        }
        Err(e) => Err(e),
    }
}

/// WMO codes mapped to the seven icons that are drawn.
fn sky(code: u64) -> &'static str {
    match code {
        0 | 1 => "clear",
        2 => "lights",
        45 | 48 => "fog",
        51..=67 | 80..=82 => "rain",
        71..=77 | 85 | 86 => "snow",
        95..=99 => "storm",
        _ => "clouds",
    }
}

/// The models announce a drizzle for every wisp of cloud, above all in the tropics: a rain that is not falling, or that is more likely
/// not to, is told as the clouds it comes from. What is not known is believed.
fn honest(code: u64, falls: bool, cover: &V) -> &'static str {
    if falls || !matches!(code, 51..=67 | 80..=82 | 95..=99) {
        return sky(code);
    }
    match cover.as_f64().unwrap_or(100.) {
        x if x < 38. => "clear",
        x if x < 76. => "lights",
        _ => "clouds",
    }
}

fn count(v: &V) -> Option<V> {
    let degrees = |x: &V| x.as_f64().map(|n| n.round() as i64);
    let c = &v["current"];
    let (h, d) = (&v["hourly"], &v["daily"]);
    let offset = v["utc_offset_seconds"].as_i64().unwrap_or(0);
    let hours: Vec<V> = h["time"]
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let s = x.as_i64()?;
            // Local time there, not here
            Some(json!({"when": s, "hour": (s + offset).rem_euclid(86400) / 3600, "degrees": degrees(&h["temperature_2m"][i])?,
                        "sky": honest(h["weather_code"][i].as_u64()?, h["precipitation_probability"][i].as_u64().is_none_or(|p| p >= 50), &h["cloud_cover"][i]), "rain": h["precipitation_probability"][i].as_u64().unwrap_or(0),
                        "night": h["is_day"][i] == 0}))
        })
        .collect();
    let days: Vec<V> = d["time"]
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let day = (x.as_i64()? + offset).div_euclid(86400);
            let likely = d["precipitation_probability_max"][i].as_u64().is_none_or(|p| p >= 50);
            let enough = d["precipitation_sum"][i].as_f64().is_none_or(|mm| mm >= 2.);
            // January 1, 1970, Thursday; Sunday is 0, like in JavaScript
            Some(json!({"day": (day + 4).rem_euclid(7), "sky": honest(d["weather_code"][i].as_u64()?, likely && enough, &json!(50)),
                        "max": degrees(&d["temperature_2m_max"][i])?, "min": degrees(&d["temperature_2m_min"][i])?,
                        "rain": d["precipitation_probability_max"][i].as_u64().unwrap_or(0), "falls": d["precipitation_sum"][i].as_f64().unwrap_or(0.)}))
        })
        .collect();
    // In minutes of the day there
    let minutes = |x: &V| {
        x.as_i64()
            .filter(|s| *s > 0)
            .map(|s| (s + offset).rem_euclid(86400) / 60)
    };
    // The first hour within the next twelve where rain is more likely than not
    let wets = |x: &&V| x["rain"].as_u64().unwrap_or(0) >= 55;
    let rain = hours.iter().take(12).find(wets).map(|x| {
        json!({"hour": x["hour"], "when": x["when"], "safe": x["rain"], "snow": x["sky"] == "snow"})
    });
    Some(
        json!({"degrees": degrees(&c["temperature_2m"])?, "sensation": degrees(&c["apparent_temperature"])?,
               "sky": honest(c["weather_code"].as_u64()?, c["precipitation"].as_f64().is_none_or(|mm| mm >= 0.1), &c["cloud_cover"]), "night": c["is_day"] == 0,
               "wind": degrees(&c["wind_speed_10m"]), "humidity": degrees(&c["relative_humidity_2m"]),
               "rain": rain, "hours": hours, "days": days,
               "dew": degrees(&c["dew_point_2m"]), "falling": c["precipitation"], "cover": degrees(&c["cloud_cover"]), "pressure": degrees(&c["pressure_msl"]),
               "from": degrees(&c["wind_direction_10m"]), "gusts": degrees(&c["wind_gusts_10m"]), "visibility": degrees(&c["visibility"]),
               "uv": c["uv_index"], "uvMax": d["uv_index_max"][0], "sunrise": minutes(&d["sunrise"][0]), "sunset": minutes(&d["sunset"][0])}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn among_namesakes_its_own() {
        let l = [
            json!({"name": "La Paz", "country": "MX", "timezone": "America/Mazatlan", "people": 215_178}),
            json!({"name": "La Paz", "country": "BO", "timezone": "America/La_Paz", "people": 812_799}),
            json!({"name": "La Paz", "country": "SV", "timezone": "America/El_Salvador"}),
            json!({"name": "La Paz", "country": "CO", "timezone": "America/Bogota", "people": 21_000}),
        ];
        assert_eq!(its_own(&l, "America/Mazatlan").unwrap()["country"], "MX");
        assert_eq!(its_own(&l, "America/Bogota").unwrap()["country"], "BO");
        assert!(its_own(&[], "").is_none());
    }

    #[test]
    fn tells_it_in_the_local_time_there() {
        let v = json!({"utc_offset_seconds": 3600,
            "current": {"temperature_2m": 3.4, "apparent_temperature": -1.6, "weather_code": 61, "is_day": 0, "wind_speed_10m": 9.9, "relative_humidity_2m": 80},
            // 23:00 and 00:00 from December 23 to 24, 2026 in Madrid
            "hourly": {"time": [1_798_063_200, 1_798_066_800], "temperature_2m": [3.4, 2.5], "precipitation_probability": [20, 80], "weather_code": [3, 73], "is_day": [0, 0]},
            "daily": {"time": [1_797_980_400], "weather_code": [95], "temperature_2m_max": [12.6], "temperature_2m_min": [1.0], "precipitation_probability_max": [null], "sunrise": [1_798_011_060]}});
        let r = count(&v).unwrap();
        assert_eq!(
            (&r["degrees"], &r["sensation"], &r["sky"], &r["night"]),
            (&json!(3), &json!(-2), &json!("rain"), &json!(true))
        );
        assert_eq!(
            r["rain"],
            json!({"hour": 0, "when": 1_798_066_800, "safe": 80, "snow": true})
        );
        assert_eq!(r["hours"][0]["hour"], 23);
        // Wednesday 23
        assert_eq!(
            r["days"][0],
            json!({"day": 3, "sky": "storm", "max": 13, "min": 1, "rain": 0, "falls": 0.0})
        );
        assert_eq!((&r["sunrise"], &r["dew"]), (&json!(511), &V::Null));
        assert!(count(&json!({"error": true})).is_none());
    }

    #[test]
    fn a_drizzle_that_does_not_fall_is_a_cloud() {
        assert_eq!(honest(61, true, &json!(20)), "rain");
        assert_eq!(honest(51, false, &json!(20)), "clear");
        assert_eq!(honest(80, false, &json!(60)), "lights");
        assert_eq!(honest(95, false, &V::Null), "clouds");
        assert_eq!(honest(73, false, &json!(10)), "snow");
    }
}
