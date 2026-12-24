//! `nakar calculate listen`: the Calculator engine. Same calculations as the launcher, one request per line.
use crate::calc::{self, Failure};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::io::{self, BufRead, Write};

const DIGITS: usize = 12;

/// Unit categories, with their units from smallest to largest; `de` is the one entered when opening.
type Measure = (
    &'static str,
    &'static str,
    &'static str,
    Vec<(&'static str, &'static str)>,
);

fn measures() -> Vec<Measure> {
    vec![
        (
            "length",
            t("Length"),
            "cm",
            vec![
                ("mm", t("Millimeters")),
                ("cm", t("Centimeters")),
                ("m", t("Meters")),
                ("km", t("Kilometers")),
                ("in", t("Inches")),
                ("ft", t("Feet")),
                ("yd", t("Yards")),
                ("mi", t("Miles")),
                ("nmi", t("Nautical miles")),
            ],
        ),
        (
            "weight",
            t("Weight"),
            "kg",
            vec![
                ("mg", t("Milligrams")),
                ("g", t("Grams")),
                ("kg", t("Kilograms")),
                ("t", t("Metric tons")),
                ("oz", t("Ounces")),
                ("lb", t("Pounds")),
            ],
        ),
        (
            "temperature",
            t("Temperature"),
            "c",
            vec![
                ("c", t("Celsius")),
                ("f", t("Fahrenheit")),
                ("k", t("Kelvin")),
            ],
        ),
        (
            "volume",
            t("Volume"),
            "l",
            vec![
                ("ml", t("Milliliters")),
                ("l", t("Liters")),
                ("m3", t("Cubic meters")),
                ("cup", t("Cups")),
                ("floz", t("Fluid ounces")),
                ("pt", t("Pints")),
                ("qt", t("Quarts")),
                ("gal", t("Gallons")),
            ],
        ),
        (
            "surface",
            t("Area"),
            "m2",
            vec![
                ("cm2", t("Square centimeters")),
                ("m2", t("Square meters")),
                ("ha", t("Hectares")),
                ("km2", t("Square kilometers")),
                ("in2", t("Square inches")),
                ("ft2", t("Square feet")),
                ("ac", t("Acres")),
            ],
        ),
        (
            "speed",
            t("Speed"),
            "km/h",
            vec![
                ("km/h", t("Kilometers per hour")),
                ("m/s", t("Meters per second")),
                ("mph", t("Miles per hour")),
                ("ft/s", t("Feet per second")),
                ("kn", t("Knots")),
            ],
        ),
        (
            "time",
            t("Time"),
            "h",
            vec![
                ("ms", t("Milliseconds")),
                ("s", t("Seconds")),
                ("min", t("Minutes")),
                ("h", t("Hours")),
                ("d", t("Days")),
                ("sem", t("Weeks")),
                ("year", t("Years")),
            ],
        ),
        (
            "data",
            t("Data"),
            "gb",
            vec![
                ("b", t("Bits")),
                ("byte", t("Bytes")),
                ("kb", t("Kilobytes")),
                ("mb", t("Megabytes")),
                ("gb", t("Gigabytes")),
                ("tb", t("Terabytes")),
                ("mib", t("Mebibytes")),
                ("gib", t("Gibibytes")),
                ("tib", t("Tebibytes")),
            ],
        ),
    ]
}

fn number(v: f64, read: usize) -> V {
    json!({ "value": v, "text": calc::fmt_read(v, read), "copy": calc::fmt_digits(v, DIGITS) })
}

/// Large values as integers; values below one with five digits, since more adds no information.
fn measure(v: f64) -> V {
    number(v, if v.abs() < 1.0 { 5 } else { 9 })
}

/// What a `q` holds: a calculation or, if written in words, a unit conversion or a date.
fn count(q: &str, degreed: bool) -> Result<V, (&'static str, &'static str)> {
    match calc::count(q, degreed) {
        Ok(v) => Ok(number(v, DIGITS)),
        Err(failure) => match calc::evaluate(q) {
            // "10 km en millas", "hoy + 45 días": the result is words
            Some(r) => Ok(json!({ "text": r.text, "copy": r.copy, "words": true })),
            None if failure == Failure::Zero => Err(("zero", t("Can't divide by zero"))),
            None => Err(("input", t("This doesn't look like a calculation"))),
        },
    }
}

fn serve(p: &V) -> Result<V, (&'static str, &'static str)> {
    let text = |k: &str| p[k].as_str().unwrap_or_default();
    match text("do") {
        "count" => count(text("q"), p["degreed"].as_bool().unwrap_or(true)),
        "measures" => {
            let list: Vec<V> = measures()
                .into_iter()
                .map(|(id, name, de, units)| {
                    let units: Vec<V> = units
                        .iter()
                        .map(|(u, n)| json!({ "id": u, "name": n, "symbol": calc::symbol(u) }))
                        .collect();
                    json!({ "id": id, "name": name, "start": de, "units": units })
                })
                .collect();
            Ok(json!({ "items": list, "comma": nakar_language::comma().to_string() }))
        }
        "pass" => {
            let value = calc::count(text("q"), true)
                .map_err(|_| ("input", t("This doesn't look like a calculation")))?;
            let de = text("de");
            let all = measures();
            let family = all
                .iter()
                .find(|m| m.3.iter().any(|(u, _)| *u == de))
                .ok_or(("input", t("This unit doesn't exist")))?;
            let list: serde_json::Map<String, V> = family
                .3
                .iter()
                .filter_map(|(u, _)| Some((u.to_string(), measure(calc::pass(value, de, u)?))))
                .collect();
            Ok(json!({ "units": list }))
        }
        _ => Err(("input", "?")),
    }
}

pub fn main(args: &[String]) -> i32 {
    if args.first().map(String::as_str) != Some("listen") {
        eprintln!("Usage: nakar calculate listen");
        return 2;
    }
    crate::setup_lifecycle();
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(p) = serde_json::from_str::<V>(&line) else {
            continue;
        };
        if p["do"].is_null() {
            continue; // cancel a request: here it is already answered
        }
        let r = match serve(&p) {
            Ok(data) => json!({ "id": p["id"], "ok": true, "data": data }),
            Err((code, error)) => {
                json!({ "id": p["id"], "ok": false, "code": code, "error": error })
            }
        };
        if writeln!(out, "{r}").and_then(|()| out.flush()).is_err() {
            break;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_units_convert_into_each_other() {
        for (id, _, first, units) in measures() {
            assert!(units.iter().any(|(u, _)| *u == first), "{id}");
            let (de, _) = units[0];
            for (a, _) in &units {
                let v = calc::pass(1.0, de, a).unwrap_or_else(|| panic!("{id}: {de} to {a}"));
                let turn = calc::pass(v, a, de).unwrap();
                assert!((turn - 1.0).abs() < 1e-9, "{id}: {a}");
                assert!(!calc::symbol(a).is_empty());
            }
        }
    }

    #[test]
    fn answers_sums_measures_and_dates() {
        let a = |v: V| serve(&v);
        assert_eq!(
            a(json!({"do": "count", "q": "1500 × 3"})).unwrap()["text"],
            "4\u{202F}500"
        );
        assert_eq!(
            a(json!({"do": "count", "q": "10 km en millas"})).unwrap()["words"],
            true
        );
        assert_eq!(
            a(json!({"do": "count", "q": "1 ÷ 0"})).unwrap_err().0,
            "zero"
        );
        let r = a(json!({"do": "pass", "q": "2,5 × 2", "de": "km"})).unwrap();
        assert_eq!(r["units"]["m"]["text"], "5\u{202F}000");
        assert!(a(json!({"do": "pass", "q": "1", "de": "ángulos"})).is_err());
    }
}
