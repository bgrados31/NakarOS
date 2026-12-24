//! Calculator, unit conversions, and simple dates in Spanish.
use nakar_language::{comma, t, tr};
use serde::Serialize;
use std::env;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct CalcResult {
    pub text: String,
    pub detail: String,
    pub copy: String,
}

pub fn evaluate(raw: &str) -> Option<CalcResult> {
    let q = raw.trim();
    if q.is_empty() || q.len() > 256 {
        return None;
    }
    if let Some(r) = try_date(q) {
        return Some(r);
    }
    if let Some(r) = try_conversion(q) {
        return Some(r);
    }
    try_math(q)
}

pub fn fmt_copy(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let clean = if v.abs() < 1e-12 { 0.0 } else { v };
    if (clean - clean.round()).abs() < 1e-9 && clean.abs() < 1e15 {
        return format!("{:.0}", clean.round());
    }
    let s = format!("{clean:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn fmt_es(v: f64) -> String {
    let raw = fmt_copy(v);
    fmt_es_raw(&raw)
}

/// A number with up to `digits` significant digits, to keep calculating with (`1234.5`, `1.2e21`).
pub fn fmt_digits(v: f64, digits: usize) -> String {
    let v: f64 = format!("{v:.*e}", digits - 1).parse().unwrap_or(v);
    if v != 0.0 && !(1e-7..1e15).contains(&v.abs()) {
        format!("{v:e}")
    } else {
        (v + 0.0).to_string()
    }
}

/// The same number in readable form: `1 234,5` or `1,2×10^21`. Can be typed back into a calculation.
pub fn fmt_read(v: f64, digits: usize) -> String {
    let raw = fmt_digits(v, digits);
    match raw.split_once('e') {
        Some((m, e)) => format!("{}×10^{e}", fmt_es_raw(m)),
        None => fmt_es_raw(&raw),
    }
}

fn fmt_es_raw(raw: &str) -> String {
    let (neg, rest) = match raw.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, raw),
    };
    let (int_part, dec_part) = match rest.split_once('.') {
        Some((i, d)) => (i, Some(d)),
        None => (rest, None),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3 + 8);
    if neg {
        grouped.push('-');
    }
    // Thousands separator using narrow no-break space (U+202F) from 4 digits onward.
    let bytes = int_part.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx).is_multiple_of(3) {
            grouped.push('\u{202F}');
        }
        grouped.push(b as char);
    }
    if let Some(d) = dec_part {
        grouped.push(comma());
        grouped.push_str(d);
    }
    grouped
}

fn fmt_short_es(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let clean = if v.abs() < 1e-12 { 0.0 } else { v };
    if clean == 0.0 {
        return "0".to_string();
    }
    let raw = if clean.abs() >= 1.0 {
        let r = (clean * 100.0).round() / 100.0;
        if (r - r.round()).abs() < 1e-9 && r.abs() < 1e15 {
            format!("{:.0}", r.round())
        } else {
            format!("{r:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        }
    } else {
        let exp = clean.abs().log10().floor() as i32;
        let decs = (3 - exp).clamp(0, 12) as usize;
        let scale = 10f64.powi(decs as i32);
        let r = (clean * scale).round() / scale;
        format!("{r:.decs$}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    };
    fmt_es_raw(&raw)
}

fn fold_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => out.push('a'),
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => out.push('e'),
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => out.push('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => out.push('o'),
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => out.push('u'),
            'ñ' | 'Ñ' => out.push('n'),
            '\u{0300}'..='\u{036f}' => {}
            _ => {
                for lc in c.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}

// ---------- Fechas ----------

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = i64::from(y) - i64::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(m);
    let d = u64::from(d);
    let give = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + give;
    era * 146_097 + doe as i64 - 719_468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let give = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * give + 2) / 153;
    let d = give - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    (y as i32, m as u32, d as u32)
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn today_ymd() -> (i32, u32, u32) {
    if let Ok(s) = env::var("NAKAR_TODAY")
        && let Some((y, m, d)) = parse_iso_date(&s)
    {
        return (y, m, d);
    }
    let mut t: libc::time_t = 0;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe {
        libc::time(&mut t);
        libc::localtime_r(&t, &mut tm);
    }
    (tm.tm_year + 1900, (tm.tm_mon + 1) as u32, tm.tm_mday as u32)
}

fn parse_iso_date(s: &str) -> Option<(i32, u32, u32)> {
    let mut it = s.trim().split('-');
    let y: i32 = it.next()?.parse().ok()?;
    let m: u32 = it.next()?.parse().ok()?;
    let d: u32 = it.next()?.parse().ok()?;
    if it.next().is_some() || !(1..=12).contains(&m) || d == 0 || d > days_in_month(y, m) {
        return None;
    }
    Some((y, m, d))
}

fn parse_month_es(tok: &str) -> Option<u32> {
    match tok {
        "ene" | "enero" | "jan" | "january" => Some(1),
        "feb" | "febrero" | "february" => Some(2),
        "mar" | "marzo" | "march" => Some(3),
        "abr" | "abril" | "apr" | "april" => Some(4),
        "may" | "mayo" => Some(5),
        "jun" | "junio" | "june" => Some(6),
        "jul" | "julio" | "july" => Some(7),
        "ago" | "agosto" | "aug" | "august" => Some(8),
        "sep" | "sept" | "septiembre" | "setiembre" | "september" => Some(9),
        "oct" | "octubre" | "october" => Some(10),
        "nov" | "noviembre" | "november" => Some(11),
        "dic" | "diciembre" | "dec" | "december" => Some(12),
        _ => None,
    }
}

fn month_short(m: u32) -> &'static str {
    match m {
        1 => t("Jan"),
        2 => t("Feb"),
        3 => t("Mar"),
        4 => t("Apr"),
        5 => t("May"),
        6 => t("Jun"),
        7 => t("Jul"),
        8 => t("Aug"),
        9 => t("Sep"),
        10 => t("Oct"),
        11 => t("Nov"),
        12 => t("Dec"),
        _ => "",
    }
}

fn parse_target_date(s: &str, today: (i32, u32, u32)) -> Option<(i32, u32, u32)> {
    let s = s.trim();
    if let Some(d) = parse_iso_date(s) {
        return Some(d);
    }
    if let Some((a, rest)) = s.split_once('/')
        && let Some((b, c)) = rest.split_once('/')
    {
        let d: u32 = a.trim().parse().ok()?;
        let m: u32 = b.trim().parse().ok()?;
        let y: i32 = c.trim().parse().ok()?;
        if (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m) {
            return Some((y, m, d));
        }
        return None;
    }
    let words: Vec<&str> = s.split_whitespace().filter(|&w| w != "de").collect();
    if words.len() < 2 || words.len() > 3 {
        return None;
    }
    let d: u32 = words[0].parse().ok()?;
    let m = parse_month_es(words[1])?;
    let y = if words.len() == 3 {
        words[2].parse::<i32>().ok()?
    } else {
        let cur = days_from_civil(today.0, today.1, today.2);
        if d <= days_in_month(today.0, m) && days_from_civil(today.0, m, d) >= cur {
            today.0
        } else {
            today.0 + 1
        }
    };
    if d == 0 || d > days_in_month(y, m) {
        return None;
    }
    Some((y, m, d))
}

fn try_date(q: &str) -> Option<CalcResult> {
    let low = fold_ascii(q).replace('−', "-");
    let today = today_ymd();
    let today_days = days_from_civil(today.0, today.1, today.2);

    // "dias hasta 25 dic" / "cuantos dias hasta ..."
    // untranslated: from here
    for prefix in [
        "dias hasta ",
        "cuantos dias hasta ",
        "falta para ",
        "dias para ",
        "days until ",
        "days to ",
    ] {
        // untranslated: to here
        if let Some(rest) = low.strip_prefix(prefix) {
            let (ty, tm, td) = parse_target_date(rest, today)?;
            let diff = days_from_civil(ty, tm, td) - today_days;
            let text = if diff == 0 {
                t("today").to_string()
            } else if diff.abs() == 1 {
                tr!("{n} day", n = diff)
            } else {
                tr!("{n} days", n = fmt_es(diff as f64))
            };
            return Some(CalcResult {
                text,
                detail: format!("{td} {} {ty}", month_short(tm)),
                copy: diff.to_string(),
            });
        }
    }

    // "hoy + 45 dias" / "hoy - 2 semanas"
    if let Some(rest) = low
        .strip_prefix("hoy")
        .or_else(|| low.strip_prefix("today"))
    {
        let rest = rest.trim_start();
        let (sign, rest) = if let Some(r) = rest.strip_prefix('+') {
            (1i64, r.trim())
        } else {
            let r = rest.strip_prefix('-')?;
            (-1i64, r.trim())
        };
        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.is_empty() || parts.len() > 2 {
            return None;
        }
        let n: i64 = parts[0].parse().ok()?;
        let unit = parts.get(1).copied().unwrap_or("dias");
        let (ry, rm, rd) = match unit {
            "d" | "dia" | "dias" | "day" | "days" => civil_from_days(today_days + sign * n),
            "sem" | "semana" | "semanas" | "week" | "weeks" => {
                civil_from_days(today_days + sign * n * 7)
            }
            "mes" | "meses" | "month" | "months" => {
                let total_m = i64::from(today.0) * 12 + i64::from(today.1 - 1) + sign * n;
                let y = total_m.div_euclid(12) as i32;
                let m = (total_m.rem_euclid(12) + 1) as u32;
                let d = today.2.min(days_in_month(y, m));
                (y, m, d)
            }
            "ano" | "anos" | "year" | "years" => {
                let y = today.0.checked_add((sign * n) as i32)?;
                let d = today.2.min(days_in_month(y, today.1));
                (y, today.1, d)
            }
            _ => return None,
        };
        return Some(CalcResult {
            text: format!("{rd} {} {ry}", month_short(rm)),
            detail: q.to_string(),
            copy: format!("{ry:04}-{rm:02}-{rd:02}"),
        });
    }

    None
}

// ---------- Conversiones ----------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dim {
    Length,
    Weight,
    Temp,
    Volume,
    Area,
    Speed,
    Data,
    Time,
}

#[derive(Clone, Copy)]
struct Unit {
    dim: Dim,
    factor: f64,
    symbol: &'static str,
    sg: &'static str,
    pl: &'static str,
    temp_kind: u8, // 0=C, 1=F, 2=K
}

impl Unit {
    fn label(&self, val: f64) -> &'static str {
        if (val.abs() - 1.0).abs() < 1e-9 {
            self.sg
        } else {
            self.pl
        }
    }
}

fn lookup_unit(raw: &str) -> Option<Unit> {
    let trimmed = raw.trim().trim_end_matches('.');
    // Distinguish B (byte) from b (bit) before folding.
    if trimmed == "B" {
        return Some(Unit {
            dim: Dim::Data,
            factor: 1.0,
            symbol: "B",
            sg: "byte",
            pl: "bytes",
            temp_kind: 0,
        });
    }
    let s = fold_ascii(trimmed)
        .replace('°', "")
        .replace('²', "2")
        .replace('³', "3");
    let u = match s.as_str() {
        // Longitud (base: m)
        "mm" | "milimetro" | "milimetros" | "millimeter" | "millimeters" => (
            Dim::Length,
            1e-3,
            "mm",
            t("millimeter"),
            t("millimeters"),
            0,
        ),
        "cm" | "centimetro" | "centimetros" | "centimeter" | "centimeters" => (
            Dim::Length,
            1e-2,
            "cm",
            t("centimeter"),
            t("centimeters"),
            0,
        ),
        "dm" | "decimetro" | "decimetros" | "decimeter" | "decimeters" => {
            (Dim::Length, 1e-1, "dm", t("decimeter"), t("decimeters"), 0)
        }
        "m" | "metro" | "metros" | "meter" | "meters" => {
            (Dim::Length, 1.0, "m", t("meter"), t("meters"), 0)
        }
        "km" | "kilometro" | "kilometros" | "kilometer" | "kilometers" => {
            (Dim::Length, 1e3, "km", t("kilometer"), t("kilometers"), 0)
        }
        "in" | "pulgada" | "pulgadas" | "inch" | "inches" => {
            (Dim::Length, 0.0254, "in", t("inch"), t("inches"), 0)
        }
        "ft" | "pie" | "pies" | "foot" | "feet" => {
            (Dim::Length, 0.3048, "ft", t("foot"), t("feet"), 0)
        }
        "yd" | "yarda" | "yardas" | "yard" | "yards" => {
            (Dim::Length, 0.9144, "yd", t("yard"), t("yards"), 0)
        }
        "mi" | "milla" | "millas" | "mile" | "miles" => {
            (Dim::Length, 1609.344, "mi", t("mile"), t("miles"), 0)
        }
        // untranslated: from here
        "nmi" | "milla nautica" | "millas nauticas" | "nautical mile" | "nautical miles" => (
            // untranslated: to here
            Dim::Length,
            1852.0,
            "nmi",
            t("nautical mile"),
            t("nautical miles"),
            0,
        ),
        // Peso (base: g)
        "mg" | "miligramo" | "miligramos" | "milligram" | "milligrams" => {
            (Dim::Weight, 1e-3, "mg", t("milligram"), t("milligrams"), 0)
        }
        "g" | "gr" | "gramo" | "gramos" | "gram" | "grams" => {
            (Dim::Weight, 1.0, "g", t("gram"), t("grams"), 0)
        }
        "kg" | "kilo" | "kilos" | "kilogramo" | "kilogramos" | "kilogram" | "kilograms" => {
            (Dim::Weight, 1e3, "kg", t("kilogram"), t("kilograms"), 0)
        }
        "t" | "ton" | "tonelada" | "toneladas" | "tons" => {
            (Dim::Weight, 1e6, "t", t("ton"), t("tons"), 0)
        }
        "oz" | "onza" | "onzas" | "ounce" | "ounces" => (
            Dim::Weight,
            28.349_523_125,
            "oz",
            t("ounce"),
            t("ounces"),
            0,
        ),
        "lb" | "lbs" | "libra" | "libras" | "pound" | "pounds" => {
            (Dim::Weight, 453.592_37, "lb", t("pound"), t("pounds"), 0)
        }
        // Temperatura
        "c" | "celsius" | "centigrado" | "centigrados" => (Dim::Temp, 1.0, "°C", "°C", "°C", 0),
        "f" | "fahrenheit" => (Dim::Temp, 1.0, "°F", "°F", "°F", 1),
        "k" | "kelvin" => (Dim::Temp, 1.0, "K", "K", "K", 2),
        // Volumen (base: L)
        "ml" | "cc" | "mililitro" | "mililitros" | "milliliter" | "milliliters" => (
            Dim::Volume,
            1e-3,
            "ml",
            t("milliliter"),
            t("milliliters"),
            0,
        ),
        "cl" | "centilitro" | "centilitros" => (
            Dim::Volume,
            1e-2,
            "cl",
            t("centiliter"),
            t("centiliters"),
            0,
        ),
        "dl" | "decilitro" | "decilitros" => {
            (Dim::Volume, 1e-1, "dl", t("deciliter"), t("deciliters"), 0)
        }
        "l" | "lt" | "litro" | "litros" | "liter" | "liters" => {
            (Dim::Volume, 1.0, "L", t("liter"), t("liters"), 0)
        }
        "m3" | "metro cubico" | "metros cubicos" => (Dim::Volume, 1000.0, "m³", "m³", "m³", 0), // untranslated
        "gal" | "galon" | "galones" | "gallon" | "gallons" => (
            Dim::Volume,
            3.785_411_784,
            "gal",
            t("gallon"),
            t("gallons"),
            0,
        ),
        "qt" | "cuarto" | "cuartos" | "quart" | "quarts" => {
            (Dim::Volume, 0.946_352_946, "qt", t("quart"), t("quarts"), 0)
        }
        "pt" | "pinta" | "pintas" | "pint" | "pints" => {
            (Dim::Volume, 0.473_176_473, "pt", t("pint"), t("pints"), 0)
        }
        "cup" | "taza" | "tazas" | "cups" => (
            Dim::Volume,
            0.236_588_236_5,
            t("cups"),
            t("cup"),
            t("cups"),
            0,
        ),
        // untranslated: from here
        "floz" | "onza liquida" | "onzas liquidas" | "fluid ounce" | "fluid ounces" => (
            // untranslated: to here
            Dim::Volume,
            0.029_573_529_562_5,
            "fl oz", // untranslated
            t("fluid ounce"),
            t("fluid ounces"),
            0,
        ),
        // Superficie (base: m2)
        "mm2" => (Dim::Area, 1e-6, "mm²", "mm²", "mm²", 0),
        "cm2" => (Dim::Area, 1e-4, "cm²", "cm²", "cm²", 0),
        "m2" | "metro cuadrado" | "metros cuadrados" => (Dim::Area, 1.0, "m²", "m²", "m²", 0), // untranslated
        "km2" => (Dim::Area, 1e6, "km²", "km²", "km²", 0),
        "ha" | "hectarea" | "hectareas" | "hectare" | "hectares" => {
            (Dim::Area, 1e4, "ha", t("hectare"), t("hectares"), 0)
        }
        "ac" | "acre" | "acres" => (Dim::Area, 4_046.856_422_4, "ac", "acre", "acres", 0),
        // untranslated: from here
        "ft2" | "pie cuadrado" | "pies cuadrados" => {
            // untranslated: to here
            (Dim::Area, 0.092_903_04, "ft²", "ft²", "ft²", 0)
        }
        "in2" => (Dim::Area, 0.000_645_16, "in²", "in²", "in²", 0),
        // Velocidad (base: m/s)
        "m/s" | "mps" => (Dim::Speed, 1.0, "m/s", "m/s", "m/s", 0),
        "km/h" | "kmh" | "kph" => (Dim::Speed, 1.0 / 3.6, "km/h", "km/h", "km/h", 0),
        "mph" => (Dim::Speed, 0.447_04, "mph", "mph", "mph", 0),
        "kn" | "kt" | "nudo" | "nudos" | "knot" | "knots" => {
            (Dim::Speed, 1852.0 / 3600.0, "kn", t("knot"), t("knots"), 0)
        }
        "ft/s" => (Dim::Speed, 0.3048, "ft/s", "ft/s", "ft/s", 0),
        // Datos (base: byte)
        "b" | "bit" | "bits" => (Dim::Data, 0.125, "bit", "bit", "bits", 0),
        "byte" | "bytes" => (Dim::Data, 1.0, "B", "byte", "bytes", 0),
        "kb" | "kilobyte" | "kilobytes" => (Dim::Data, 1e3, "KB", "KB", "KB", 0),
        "mb" | "megabyte" | "megabytes" => (Dim::Data, 1e6, "MB", "MB", "MB", 0),
        "gb" | "gigabyte" | "gigabytes" => (Dim::Data, 1e9, "GB", "GB", "GB", 0),
        "tb" | "terabyte" | "terabytes" => (Dim::Data, 1e12, "TB", "TB", "TB", 0),
        "kib" | "kibibyte" | "kibibytes" => (Dim::Data, 1024.0, "KiB", "KiB", "KiB", 0),
        "mib" | "mebibyte" | "mebibytes" => (Dim::Data, 1_048_576.0, "MiB", "MiB", "MiB", 0),
        "gib" | "gibibyte" | "gibibytes" => (Dim::Data, 1_073_741_824.0, "GiB", "GiB", "GiB", 0),
        "tib" | "tebibyte" | "tebibytes" => {
            (Dim::Data, 1_099_511_627_776.0, "TiB", "TiB", "TiB", 0)
        }
        // Tiempo (base: s)
        "ms" | "milisegundo" | "milisegundos" | "millisecond" | "milliseconds" => (
            Dim::Time,
            1e-3,
            "ms",
            t("millisecond"),
            t("milliseconds"),
            0,
        ),
        "s" | "seg" | "segundo" | "segundos" | "second" | "seconds" => {
            (Dim::Time, 1.0, "s", t("second"), t("seconds"), 0)
        }
        "min" | "minuto" | "minutos" | "minute" | "minutes" => {
            (Dim::Time, 60.0, "min", t("minute"), t("minutes"), 0)
        }
        "h" | "hr" | "hora" | "horas" | "hour" | "hours" => {
            (Dim::Time, 3600.0, "h", t("hour"), t("hours"), 0)
        }
        "d" | "dia" | "dias" | "day" | "days" => (Dim::Time, 86_400.0, "d", t("day"), t("days"), 0),
        "sem" | "semana" | "semanas" | "week" | "weeks" => {
            (Dim::Time, 604_800.0, t("wk"), t("week"), t("weeks"), 0)
        }
        "mes" | "meses" | "month" | "months" => (
            Dim::Time,
            2_592_000.0,
            t("months"),
            t("month"),
            t("months"),
            0,
        ),
        "ano" | "anos" | "year" | "years" => (
            Dim::Time,
            31_536_000.0,
            t("years"),
            t("year"),
            t("years"),
            0,
        ),
        _ => return None,
    };
    Some(Unit {
        dim: u.0,
        factor: u.1,
        symbol: u.2,
        sg: u.3,
        pl: u.4,
        temp_kind: u.5,
    })
}

fn convert_value(val: f64, src: Unit, dst: Unit) -> Option<f64> {
    if src.dim != dst.dim {
        return None;
    }
    if src.dim == Dim::Temp {
        let c = match src.temp_kind {
            0 => val,
            1 => (val - 32.0) * 5.0 / 9.0,
            _ => val - 273.15,
        };
        let out = match dst.temp_kind {
            0 => c,
            1 => c * 9.0 / 5.0 + 32.0,
            _ => c + 273.15,
        };
        return Some(out);
    }
    Some(val * src.factor / dst.factor)
}

fn try_conversion(q: &str) -> Option<CalcResult> {
    // Looks for separator " en ", " a ", " to ", " in ", " -> "
    let lower = q.to_lowercase();
    let mut split: Option<(usize, usize)> = None;
    for sep in [" en ", " a ", " to ", " -> ", " in "] {
        if let Some(pos) = lower.find(sep) {
            split = Some((pos, pos + sep.len()));
            break;
        }
    }
    let (lhs_end, rhs_start) = split?;
    let lhs = q[..lhs_end].trim();
    let rhs = q[rhs_start..].trim();
    let dst = lookup_unit(rhs)?;

    // Splits the leading number from the source unit (accepts "30c" or "30 c" or "-10,5 °C").
    let mut num_end = 0;
    let bytes = lhs.as_bytes();
    if bytes.first().is_some_and(|&b| b == b'+' || b == b'-') {
        num_end = 1;
    }
    while num_end < bytes.len()
        && (bytes[num_end].is_ascii_digit() || bytes[num_end] == b'.' || bytes[num_end] == b',')
    {
        num_end += 1;
    }
    if num_end == 0 {
        return None;
    }
    let num_str = lhs[..num_end].replace(',', ".");
    let val: f64 = num_str.parse().ok()?;
    if !val.is_finite() {
        return None;
    }
    let src_str = lhs[num_end..].trim();
    let src = lookup_unit(src_str)?;
    let out = convert_value(val, src, dst)?;
    if !out.is_finite() {
        return None;
    }
    Some(CalcResult {
        text: format!("{} {}", fmt_short_es(out), dst.label(out)),
        detail: format!(
            "{} {} = {} {}",
            fmt_short_es(val),
            src.symbol,
            fmt_short_es(out),
            dst.symbol
        ),
        copy: fmt_copy(out),
    })
}

// ---------- Arithmetic ----------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    Bang,
    LParen,
    RParen,
}

/// "1234,5", "1234.5", "1.234,5", and "1.234.567". A single separator is always the decimal separator.
pub fn number(raw: &str) -> Option<f64> {
    let decimal = match (raw.matches('.').count(), raw.matches(',').count()) {
        (0, 0) => None,
        (1, 0) => Some('.'),
        (0, 1) => Some(','),
        (_, 0) | (0, _) => None,
        (_, 1) if raw.rfind(',') > raw.rfind('.') => Some(','),
        (1, _) if raw.rfind('.') > raw.rfind(',') => Some('.'),
        _ => return None,
    };
    let (whole, rest) = match decimal.and_then(|d| raw.split_once(d)) {
        Some((e, r)) => (e, r),
        None => (raw, ""),
    };
    if whole.split(['.', ',']).skip(1).any(|g| g.len() != 3) {
        return None;
    }
    let clean = format!("{}.{rest}0", whole.replace(['.', ','], ""));
    clean.parse().ok()
}

fn tokenize(s: &str) -> Option<Vec<Tok>> {
    let mut toks = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                toks.push(Tok::Plus);
                i += 1;
            }
            '-' | '−' | '–' => {
                toks.push(Tok::Minus);
                i += 1;
            }
            '*' | '×' | '·' => {
                toks.push(Tok::Star);
                i += 1;
            }
            '/' | '÷' => {
                toks.push(Tok::Slash);
                i += 1;
            }
            '^' => {
                toks.push(Tok::Caret);
                i += 1;
            }
            '%' => {
                toks.push(Tok::Percent);
                i += 1;
            }
            '!' => {
                toks.push(Tok::Bang);
                i += 1;
            }
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
            }
            'π' => {
                toks.push(Tok::Ident("pi".into()));
                i += 1;
            }
            '√' => {
                toks.push(Tok::Ident("sqrt".into()));
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' || c == ',' => {
                let mut raw = String::new();
                while let Some(&ch) = chars.get(i) {
                    // "1 234,5", as written here: the narrow space between digits does not separate numbers
                    let thin = matches!(ch, '\u{202F}' | '\u{A0}')
                        && chars.get(i + 1).is_some_and(char::is_ascii_digit);
                    if !(ch.is_ascii_digit() || ch == '.' || ch == ',' || thin) {
                        break;
                    }
                    if !thin {
                        raw.push(ch);
                    }
                    i += 1;
                }
                let v = number(&raw)?;
                toks.push(Tok::Num(v));
            }
            c if c.is_alphabetic() => {
                let start = i;
                while i < chars.len() && chars[i].is_alphabetic() {
                    i += 1;
                }
                let raw: String = chars[start..i].iter().collect();
                toks.push(Tok::Ident(fold_ascii(&raw)));
            }
            _ => return None,
        }
    }
    Some(toks)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    has_op: bool,
    /// Like a calculator: "2π" and "3(4+1)" multiply.
    loose: bool,
    degrees: bool,
    between_zero: bool,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let (mut lhs, _) = self.parse_term()?;
        while let Some(op @ (Tok::Plus | Tok::Minus)) = self.peek().cloned() {
            self.pos += 1;
            self.has_op = true;
            let (rhs, is_pct) = self.parse_term()?;
            let delta = if is_pct { lhs * rhs } else { rhs };
            lhs = if op == Tok::Plus {
                lhs + delta
            } else {
                lhs - delta
            };
        }
        Some(lhs)
    }

    fn parse_term(&mut self) -> Option<(f64, bool)> {
        let (mut lhs, mut pct) = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.pos += 1;
                    self.has_op = true;
                    let (rhs, _) = self.parse_unary()?;
                    lhs *= rhs;
                    pct = false;
                }
                Some(Tok::Slash) => {
                    self.pos += 1;
                    self.has_op = true;
                    let (rhs, _) = self.parse_unary()?;
                    if rhs == 0.0 {
                        self.between_zero = true;
                        return None;
                    }
                    lhs /= rhs;
                    pct = false;
                }
                Some(Tok::Percent) => {
                    // If followed by an operand, '%' is modulo; otherwise it is postfix percentage.
                    let next_is_operand = matches!(
                        self.toks.get(self.pos + 1),
                        Some(Tok::Num(_) | Tok::Ident(_) | Tok::LParen)
                    );
                    if next_is_operand {
                        self.pos += 1;
                        self.has_op = true;
                        let (rhs, _) = self.parse_unary()?;
                        if rhs == 0.0 {
                            self.between_zero = true;
                            return None;
                        }
                        lhs %= rhs;
                        pct = false;
                    } else {
                        break;
                    }
                }
                Some(Tok::Ident(_) | Tok::LParen) if self.loose => {
                    self.has_op = true;
                    let (rhs, _) = self.parse_power()?;
                    lhs *= rhs;
                    pct = false;
                }
                _ => break,
            }
        }
        Some((lhs, pct))
    }

    fn parse_unary(&mut self) -> Option<(f64, bool)> {
        match self.peek() {
            Some(Tok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Tok::Minus) => {
                self.pos += 1;
                let (v, pct) = self.parse_unary()?;
                Some((-v, pct))
            }
            _ => self.parse_power(),
        }
    }

    // exponentiation binds tighter than unary minus: −2² is −4
    fn parse_power(&mut self) -> Option<(f64, bool)> {
        let (base, pct) = self.parse_postfix()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.pos += 1;
            self.has_op = true;
            let (exp, _) = self.parse_unary()?;
            return Some((base.powf(exp), false));
        }
        Some((base, pct))
    }

    fn parse_postfix(&mut self) -> Option<(f64, bool)> {
        let mut val = self.parse_primary()?;
        let mut is_pct = false;
        while matches!(self.peek(), Some(Tok::Bang)) {
            self.pos += 1;
            self.has_op = true;
            if val < 0.0 || val > 170.0 || val.fract() != 0.0 {
                return None;
            }
            val = (1..=val as u32).map(f64::from).product();
        }
        if matches!(self.peek(), Some(Tok::Percent)) {
            let next_is_operand = matches!(
                self.toks.get(self.pos + 1),
                Some(Tok::Num(_) | Tok::Ident(_) | Tok::LParen)
            );
            if !next_is_operand {
                self.pos += 1;
                self.has_op = true;
                val /= 100.0;
                is_pct = true;
            }
        }
        Some((val, is_pct))
    }

    fn parse_primary(&mut self) -> Option<f64> {
        match self.next()? {
            Tok::Num(v) => Some(v),
            Tok::LParen => {
                let v = self.parse_expr()?;
                if self.next() != Some(Tok::RParen) {
                    return None;
                }
                Some(v)
            }
            Tok::Ident(name) => match name.as_str() {
                "pi" => {
                    self.has_op = true;
                    Some(std::f64::consts::PI)
                }
                "e" => {
                    self.has_op = true;
                    Some(std::f64::consts::E)
                }
                "sqrt" | "raiz" | "sin" | "sen" | "cos" | "tan" | "asin" | "asen" | "arcsen"
                | "acos" | "arccos" | "atan" | "arctan" | "ln" | "log" | "abs" => {
                    self.has_op = true;
                    let arg = if matches!(self.peek(), Some(Tok::LParen)) {
                        self.pos += 1;
                        let v = self.parse_expr()?;
                        if self.next() != Some(Tok::RParen) {
                            return None;
                        }
                        v
                    } else if matches!(self.peek(), Some(Tok::Minus)) {
                        self.parse_unary()?.0
                    } else {
                        self.parse_postfix()?.0
                    };
                    let turn = if self.degrees {
                        std::f64::consts::PI / 180.0
                    } else {
                        1.0
                    };
                    // sin(180°) is 0, not 0,00000000000000012
                    let exact = |v: f64| (v * 1e15).round() / 1e15;
                    let res = match name.as_str() {
                        "sqrt" | "raiz" => arg.sqrt(),
                        "sin" | "sen" => exact((arg * turn).sin()),
                        "cos" => exact((arg * turn).cos()),
                        "tan" if exact((arg * turn).cos()) == 0.0 => return None,
                        "tan" => exact((arg * turn).tan()),
                        "asin" | "asen" | "arcsen" => arg.asin() / turn,
                        "acos" | "arccos" => arg.acos() / turn,
                        "atan" | "arctan" => arg.atan() / turn,
                        "ln" => arg.ln(),
                        "log" => arg.log10(),
                        "abs" => arg.abs(),
                        _ => return None,
                    };
                    Some(res)
                }
                _ => None,
            },
            _ => None,
        }
    }
}

fn try_math(q: &str) -> Option<CalcResult> {
    // "15 % de 240" -> "(15 / 100) * (240)"
    let low = fold_ascii(q);
    if let Some((end, follows)) = so_much_of(&low) {
        let a = low[..end].trim();
        let b = low[follows..].trim();
        let rewritten = format!("({a}) / 100 * ({b})");
        let val = eval_expr(&rewritten, true)?;
        return Some(CalcResult {
            text: fmt_es(val),
            detail: q.to_string(),
            copy: fmt_copy(val),
        });
    }
    let val = eval_expr(q, false)?;
    Some(CalcResult {
        text: fmt_es(val),
        detail: q.to_string(),
        copy: fmt_copy(val),
    })
}

fn eval_expr(q: &str, force_op: bool) -> Option<f64> {
    let toks = tokenize(q)?;
    if toks.is_empty() {
        return None;
    }
    let mut p = Parser {
        toks,
        pos: 0,
        has_op: force_op,
        loose: false,
        degrees: false,
        between_zero: false,
    };
    let val = p.parse_expr()?;
    if p.pos != p.toks.len() || !p.has_op || !val.is_finite() {
        return None;
    }
    Some(val)
}

/// Where the "% de " of "15 % de 240" is and where the calculation continues.
fn so_much_of(q: &str) -> Option<(usize, usize)> {
    ["% de ", "% of "]
        .iter()
        .find_map(|m| q.find(m).map(|i| (i, i + m.len())))
}

/// Why a calculation fails.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Failure {
    Zero,
    Odd,
}

/// Calculator evaluation: accepts a bare number, unclosed parentheses, and "2π" multiplication.
pub fn count(q: &str, degrees: bool) -> Result<f64, Failure> {
    let low = fold_ascii(q);
    let q = match so_much_of(&low) {
        Some((a, b)) => format!("({}) / 100 * ({})", &low[..a], &low[b..]),
        None => low,
    };
    let mut toks = tokenize(&q).ok_or(Failure::Odd)?;
    let opened = toks.iter().filter(|t| **t == Tok::LParen).count();
    let closed = toks.iter().filter(|t| **t == Tok::RParen).count();
    toks.extend((closed..opened).map(|_| Tok::RParen));
    if toks.is_empty() || toks.len() > 400 {
        return Err(Failure::Odd);
    }
    let mut p = Parser {
        toks,
        pos: 0,
        has_op: true,
        loose: true,
        degrees,
        between_zero: false,
    };
    match p.parse_expr() {
        Some(v) if p.pos == p.toks.len() && v.is_finite() => Ok(v),
        _ if p.between_zero => Err(Failure::Zero),
        _ => Err(Failure::Odd),
    }
}

/// `value` from one unit to another of the same kind.
pub fn pass(value: f64, de: &str, a: &str) -> Option<f64> {
    convert_value(value, lookup_unit(de)?, lookup_unit(a)?).filter(|v| v.is_finite())
}

pub fn symbol(unit: &str) -> &'static str {
    lookup_unit(unit).map_or("", |u| u.symbol)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_and_discard() {
        assert_eq!(evaluate("100 / 8").unwrap().text, "12.5");
        assert_eq!(evaluate("100 / 8").unwrap().copy, "12.5");
        assert_eq!(evaluate("15 % de 240").unwrap().copy, "36");
        assert_eq!(evaluate("240 + 15 %").unwrap().copy, "276");
        assert_eq!(evaluate("240 - 15%").unwrap().copy, "204");
        assert_eq!(evaluate("raíz(81)").unwrap().copy, "9");
        assert_eq!(evaluate("2^10").unwrap().text, "1\u{202F}024");
        assert_eq!(evaluate("10 % 3").unwrap().copy, "1");
        assert!(evaluate("2024").is_none());
        assert!(evaluate("foto-1").is_none());
        assert!(evaluate("hola mundo").is_none());
    }

    #[test]
    fn calculator_sums() {
        let c = |q| count(q, true).map(|v| fmt_digits(v, 12));
        for (q, leaves) in [
            ("5", "5"),
            ("0,1 + 0,2", "0.3"),
            ("2(3 + 4", "14"),
            ("2π", "6.28318530718"),
            ("−2^2", "-4"),
            ("2^−1", "0.5"),
            ("2^3^2", "512"),
            ("5!", "120"),
            ("√9 + 1", "4"),
            ("sen(30)", "0.5"),
            ("sen(180)", "0"),
            ("acos(0)", "90"),
            ("200 + 19%", "238"),
            ("15% de 240", "36"),
            ("15% of 240", "36"),
            ("1\u{202F}234,5 × 2", "2469"),
            ("1.234,5 + 1", "1235.5"),
            ("1.234.567", "1234567"),
            ("1 ÷ 3", "0.333333333333"),
            ("10^21", "1e21"),
        ] {
            assert_eq!(c(q).as_deref(), Ok(leaves), "{q}");
        }
        assert_eq!(count("sen(π ÷ 2)", false), Ok(1.0));
        assert_eq!(c("5 ÷ 0"), Err(Failure::Zero));
        for q in [
            "", "5 +", "hola", "1 2", "1.2.3", "tan(90)", "(−3)!", "171!",
        ] {
            assert_eq!(c(q), Err(Failure::Odd), "{q}");
        }
        assert_eq!(fmt_read(1.5e21, 12), "1.5×10^21");
        assert_eq!(fmt_read(-1234567.25, 12), "-1\u{202F}234\u{202F}567.25");
        assert_eq!(count(&fmt_read(1.5e21, 12), true), Ok(1.5e21));
    }

    #[test]
    fn conversions() {
        let r = evaluate("30 c en f").unwrap();
        assert_eq!(r.copy, "86");
        assert_eq!(r.text, "86 °F");
        let r = evaluate("2 h en minutos").unwrap();
        assert_eq!(r.copy, "120");
        assert_eq!(r.text, "120 minutes");
        let r = evaluate("1 KiB en B").unwrap();
        assert_eq!(r.copy, "1024");
        assert_eq!(r.text, "1\u{202F}024 bytes");
        let r = evaluate("1 KB en B").unwrap();
        assert_eq!(r.copy, "1000");
        let r = evaluate("10 km en millas").unwrap();
        assert_eq!(r.text, "6.21 miles");
        assert!(r.copy.starts_with("6.2137"));
        let r = evaluate("123 m en millas").unwrap();
        assert_eq!(r.text, "0.07643 miles");
        assert_eq!(evaluate("10 km to miles").unwrap().copy, "6.213712");
        assert_eq!(evaluate("5 ft in in").unwrap().copy, "60");
        assert!(evaluate("today + 45 days").is_some());
        let r = evaluate("70 kg a lb").unwrap();
        assert_eq!(r.text, "154.32 pounds");
        assert!(r.copy.starts_with("154.323"));
        // both input languages produce the same result in the active language
        assert_eq!(
            evaluate("15 % de 240").unwrap().text,
            evaluate("15% of 240").unwrap().text
        );
        assert_eq!(
            evaluate("10 km a millas").unwrap().text,
            evaluate("10 km to miles").unwrap().text
        );
    }

    #[test]
    fn result_in_spanish() {
        // Its own file: when packaging, only the rust/ folder is present
        let languages = std::env::temp_dir().join(format!("nakar-spanish-{}", std::process::id()));
        std::fs::create_dir_all(&languages).unwrap();
        let texts = r#"{"1.5": "1,5", "miles": "millas", "{n} days": "{n} días", "Dec": "dic"}"#; // untranslated
        std::fs::write(languages.join("es.json"), texts).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "calc::tests::check_spanish", "--ignored"])
            .env("LC_ALL", "es_ES.UTF-8")
            .env("NAKAR_LANGUAGES", &languages)
            .env("NAKAR_TODAY", "2026-12-20")
            .output()
            .unwrap();
        std::fs::remove_dir_all(&languages).unwrap();
        assert!(
            out.status.success(),
            "failed in Spanish:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    #[ignore]
    fn check_spanish() {
        assert_eq!(evaluate("100 / 8").unwrap().text, "12,5");
        assert_eq!(evaluate("15 % de 240").unwrap().text, "36");
        assert_eq!(evaluate("15% of 240").unwrap().text, "36");
        assert_eq!(evaluate("10 km a millas").unwrap().text, "6,21 millas");
        assert_eq!(evaluate("10 km to miles").unwrap().text, "6,21 millas");
        assert_eq!(evaluate("dias hasta 25 dic").unwrap().text, "5 días");
        assert_eq!(evaluate("days until 25 dec").unwrap().text, "5 días");
        assert_eq!(evaluate("days until 25 dec").unwrap().detail, "25 dic 2026");
        assert_eq!(evaluate("hoy + 5 dias").unwrap().text, "25 dic 2026");
        assert_eq!(evaluate("today + 5 days").unwrap().text, "25 dic 2026");
    }
}
