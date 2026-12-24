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
            let (code, zone) = (cols.next()?, cols.nth(1)?.trim());
            let city = CITIES
                .iter()
                .find(|c| c.0 == zone)
                .map_or_else(|| zone.rsplit('/').next().unwrap_or(zone).replace('_', " "), |c| c.1.to_owned());
            Some(json!({"zone": zone, "city": city, "code": code, "country": name(code), "layout": layout(code)}))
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
        // Each country in each of our languages: { "es": { "PE": "Perú" } }
        "countries": fs::read_to_string("/etc/nakar/countries").ok().and_then(|t| serde_json::from_str::<V>(&t).ok()).unwrap_or_else(|| json!({})),
        "layouts": nakar_settings::layouts(),
    })
}

#[test]
fn lists() {
    let zones =
        "# x\nPE\t-1203-07703\tAmerica/Lima\nMX\t+1924-09909\tAmerica/Mexico_City\tCentral\n";
    let l = cities(zones, "MX\tMexico\nPE\tPeru\n");
    assert_eq!(l.len(), 2);
    assert_eq!(l[0]["city"], "Ciudad de México");
    assert_eq!(l[1]["country"], "Peru");
    assert_eq!(l[1]["layout"], "latam");
    assert_eq!(
        formats("es_PE.UTF-8/UTF-8 en_US.UTF-8/UTF-8 C.UTF-8/UTF-8 es_ES@euro/X"),
        ["en_US", "es_PE"]
    );
}
