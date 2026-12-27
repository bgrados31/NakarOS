//! What the person can choose from: cities with their clock, ways of writing dates, and keyboards.
use serde_json::{Value as V, json};
use std::fs;

/// How each city is written: the time zone list only has plain letters.
// untranslated: from here, proper names
const CITIES: &[(&str, &str)] = &[
    ("America/Argentina/Buenos_Aires", "Buenos Aires"),
    ("America/Argentina/Cordoba", "Córdoba"),
    ("America/Argentina/Tucuman", "Tucumán"),
    ("America/Asuncion", "Asunción"),
    ("America/Bogota", "Bogotá"),
    ("America/Cancun", "Cancún"),
    ("America/Ciudad_Juarez", "Ciudad Juárez"),
    ("America/Mazatlan", "Mazatlán"),
    ("America/Merida", "Mérida"),
    ("America/Mexico_City", "Ciudad de México"),
    ("America/Bahia_Banderas", "Bahía de Banderas"),
    ("America/Panama", "Panamá"),
    ("America/Sao_Paulo", "São Paulo"),
    ("Atlantic/Canary", "Las Palmas"),
];

/// The keyboard sold in each country, when it is not the one from its language.
fn layout(country: &str) -> &'static str {
    match country {
        "MX" | "GT" | "HN" | "SV" | "NI" | "CR" | "PA" | "CU" | "DO" | "PR" | "CO" | "VE"
        | "EC" | "PE" | "BO" | "CL" | "AR" | "UY" | "PY" => "latam",
        "ES" => "es",
        "BR" => "br",
        "PT" => "pt",
        "GB" => "gb",
        "IE" => "ie",
        "FR" => "fr",
        "BE" => "be",
        "CH" | "LI" => "ch",
        "DE" | "AT" => "de",
        "IT" => "it",
        "NL" => "nl",
        "DK" => "dk",
        "NO" => "no",
        "SE" => "se",
        "FI" => "fi",
        "PL" => "pl",
        "CZ" => "cz",
        "TR" => "tr",
        "RU" => "ru",
        "UA" => "ua",
        "JP" => "jp",
        "KR" => "kr",
        _ => "us",
    }
}

/// "-1203-07703" or "+404251-0740023": degrees and minutes, or also seconds. Latitude and longitude, for the map.
fn coordinates(text: &str) -> Option<(f64, f64)> {
    let half = text.get(1..)?.find(['+', '-'])? + 1;
    let one = |t: &str, wide: usize| {
        let n = |a: usize, b: usize| t.get(a..b).map_or(Some(0.0), |x| x.parse::<f64>().ok());
        let v = n(1, 1 + wide)? + n(1 + wide, 3 + wide)? / 60.0 + n(3 + wide, 5 + wide)? / 3600.0;
        Some(if t.starts_with('-') { -v } else { v })
    };
    Some((one(&text[..half], 2)?, one(&text[half..], 3)?))
}

/// The languages NakarOS itself speaks: English, and one file each.
pub fn spoken(folder: &str) -> Vec<String> {
    let mut all: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".json")?.to_owned()))
        .collect();
    all.push("en".into());
    all.sort_unstable();
    all
}

/// Every time zone with its city and country: `zone.tab` has one line for each.
pub fn cities(zones: &str, countries: &str) -> Vec<V> {
    let name = |code: &str| {
        countries
            .lines()
            .find_map(|l| l.strip_prefix(code)?.strip_prefix('\t'))
            .unwrap_or(code)
            .to_owned()
    };
    let mut list: Vec<V> = zones
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut cols = l.split('\t');
            let (code, at, zone) = (cols.next()?, cols.next()?, cols.next()?.trim());
            let (lat, lon) = coordinates(at).unwrap_or_default();
            let city = CITIES
                .iter()
                .find(|c| c.0 == zone)
                .map_or_else(|| zone.rsplit('/').next().unwrap_or(zone).replace('_', " "), |c| c.1.to_owned());
            Some(json!({"zone": zone, "city": city, "code": code, "country": name(code), "layout": layout(code), "lat": lat, "lon": lon}))
        })
        .collect();
    list.sort_by_cached_key(|v| v["city"].as_str().unwrap_or_default().to_owned());
    list
}

/// The languages the installed system knows how to write in: "es_PE", "en_US"…
pub fn formats(list: &str) -> Vec<String> {
    let mut all: Vec<String> = list
        .split_whitespace()
        .filter_map(|l| l.split(['.', '/']).next())
        .filter(|l| l.contains('_') && !l.contains('@'))
        .map(str::to_owned)
        .collect();
    all.sort_unstable();
    all.dedup();
    all
}

pub fn read() -> V {
    let tab = |n: &str| {
        ["/etc/zoneinfo", "/usr/share/zoneinfo"]
            .iter()
            .find_map(|d| fs::read_to_string(format!("{d}/{n}")).ok())
            .unwrap_or_default()
    };
    // Left by the disc (nix/installer.nix)
    let locales = fs::read_to_string("/etc/nakar/locales").unwrap_or_else(|_| "en_US es_ES".into());
    json!({
        "cities": cities(&tab("zone.tab"), &tab("iso3166.tab")),
        "formats": formats(&locales),
        "spoken": spoken(&std::env::var("NAKAR_LANGUAGES").unwrap_or_default()),
        // Each country in each of our languages: { "es": { "PE": "Perú" } }
        "countries": fs::read_to_string("/etc/nakar/countries").ok().and_then(|t| serde_json::from_str::<V>(&t).ok()).unwrap_or_else(|| json!({})),
        "layouts": nakar_settings::layouts(),
        // Each keyboard in each of our languages: { "es": { "Spanish (Dvorak)": "Español (Dvorak)" } }
        "keyboards": fs::read_to_string("/etc/nakar/keyboards").ok().and_then(|t| serde_json::from_str::<V>(&t).ok()).unwrap_or_else(|| json!({})),
    })
}

#[test]
fn lists() {
    let zones =
        "# x\nPE\t-1203-07703\tAmerica/Lima\nMX\t+1924-09909\tAmerica/Mexico_City\tCentral\n";
    let l = cities(zones, "MX\tMexico\nPE\tPeru\n");
    assert_eq!(l.len(), 2);
    assert_eq!(l[0]["city"], "Ciudad de México");
    assert_eq!(l[1]["lat"].as_f64().unwrap().round(), -12.0);
    assert_eq!(l[1]["lon"].as_f64().unwrap().round(), -77.0);
    let york = coordinates("+404251-0740023").unwrap();
    assert!((york.0 - 40.714).abs() < 0.01 && (york.1 + 74.006).abs() < 0.01);
    assert_eq!(coordinates("nothing"), None);
    assert_eq!(spoken("/nowhere"), ["en"]);
    assert_eq!(l[1]["country"], "Peru");
    assert_eq!(l[1]["layout"], "latam");
    assert_eq!(
        formats("es_PE.UTF-8/UTF-8 en_US.UTF-8/UTF-8 C.UTF-8/UTF-8 es_ES@euro/X"),
        ["en_US", "es_PE"]
    );
}
