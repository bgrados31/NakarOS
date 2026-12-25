//! The shape of windows requested by the theme, in the [Nakar] group of kwinrc, where `windows/decoration.cpp` reads it.
//! Sent by the desktop on theme or mode change. If it was already like that, nothing is written and KWin is not disturbed.
use super::*;
use zbus::blocking::Proxy;

/// From what the theme says, already resolved, to kwinrc keys. Anything missing falls back to NakarOS defaults.
fn keys(m: &V) -> Vec<(&'static str, Option<String>)> {
    let number = |v: &V, a: f64, b: f64| v.as_f64().map(|n| n.clamp(a, b));
    let text = |n: f64| format!("{}", (n * 100.0).round() / 100.0);
    let color = |v: &V| {
        v.as_str()
            .filter(|c| {
                c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
            })
            .map(String::from)
    };
    let radio = match m["radius"].as_array() {
        Some(l) if l.len() == 4 => l
            .iter()
            .map(|r| number(r, 0.0, 40.0).map(text))
            .collect::<Option<Vec<_>>>()
            .map(|v| v.join(",")),
        _ => number(&m["radius"], 0.0, 40.0).map(text),
    };
    vec![
        ("Radius", radio),
        (
            "Height",
            number(&m["title"]["height"], 34.0, 56.0).map(text),
        ),
        (
            "Title",
            (m["title"]["align"] == "left").then(|| "left".into()),
        ),
        ("BarColor", color(&m["title"]["color"])),
        ("BarColorOff", color(&m["title"]["inactive"])),
        ("BarText", color(&m["title"]["text"])),
        ("Shadow", number(&m["shadow"], 0.0, 2.0).map(text)),
        ("Edge", number(&m["border"]["width"], 0.0, 4.0).map(text)),
        (
            "EdgeColor",
            color(&m["border"]["color"]).or_else(|| color(&m["border"]["color"][0])),
        ),
        ("EdgeColorOff", color(&m["border"]["inactive"])),
        ("Buttons", number(&m["buttons"], 0.0, 15.0).map(text)),
        ("Light", light(m)),
        // whether the glass of KWin is the theme's: without it, what the person chose there is not touched
        ("Glass", m["glass"].is_object().then(|| "true".into())),
    ]
}

/// The border of several colours, the glow, the current and the corners of the window in front, for `windows/light.cpp`: one line of JSON where
/// everything has already been checked. Nothing, if the theme asks for none of it.
fn light(m: &V) -> Option<String> {
    let hex = |v: &V| {
        v.as_str()
            .filter(|c| {
                [7, 9].contains(&c.len())
                    && c.starts_with('#')
                    && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
            })
            .map(String::from)
    };
    let hexes = |v: &V| -> Vec<String> {
        v.as_array()
            .map(|l| l.iter().filter_map(hex).take(8).collect())
            .unwrap_or_default()
    };
    let number = |v: &V, default: f64, a: f64, b: f64| v.as_f64().unwrap_or(default).clamp(a, b);
    let (border, glow) = (&m["border"], &m["glow"]);
    let mut o = json!({});
    let several = hexes(&border["color"]);
    if several.len() > 1 {
        o["border"] = json!(several);
        o["turn"] = json!(number(&border["turn"], 0.0, 0.0, 600.0));
    }
    let around = hexes(&glow["colors"]);
    if !around.is_empty() {
        o["around"] = json!(around);
    }
    if let Some(off) = hex(&glow["inactive"]) {
        o["off"] = json!(off);
    }
    if !around.is_empty() || !o["off"].is_null() {
        o["range"] = json!(number(&glow["range"], 24.0, 1.0, 50.0));
    }
    let within = hexes(&glow["inside"]["colors"]);
    if !within.is_empty() {
        o["within"] = json!(within);
        o["depth"] = json!(number(&glow["inside"]["range"], 12.0, 1.0, 80.0));
    }
    let (current, corners) = (&m["current"], &m["corners"]);
    if let Some(color) = hex(&current["color"]) {
        o["current"] = json!({"hot": hex(&current["hot"]).unwrap_or_else(|| color.clone()), "color": color, "count": number(&current["count"], 1.0, 1.0, 4.0).round(),
            "length": number(&current["length"], 0.2, 0.02, 1.0), "swing": number(&current["swing"], 4.0, 0.0, 12.0), "lap": number(&current["lap"], 9.0, 2.0, 600.0)});
    }
    if let Some(color) = hex(&corners["color"]) {
        o["corners"] = json!({"color": color, "length": number(&corners["length"], 14.0, 2.0, 80.0), "width": number(&corners["width"], 2.0, 0.5, 6.0),
            "out": number(&corners["out"], 5.0, 0.0, 30.0)});
    }
    if o.as_object()?.is_empty() {
        return None;
    }
    o["width"] = json!(number(&border["width"], 1.0, 0.0, 4.0));
    o["still"] = json!(m["still"] == true);
    o["calm"] = json!(m["calm"] == true);
    Some(o.to_string())
}

/// How KWin blurs what is behind something see-through.
fn glass(m: &V) -> Vec<(&'static str, Option<String>)> {
    let whole = |v: &V, a: f64, b: f64| v.as_f64().map(|n| format!("{}", n.clamp(a, b).round()));
    let g = &m["glass"];
    vec![
        ("BlurStrength", whole(&g["blur"], 1.0, 15.0)),
        ("NoiseStrength", whole(&g["noise"], 0.0, 14.0)),
        ("Saturation", whole(&g["saturation"], 0.0, 200.0)),
    ]
}

pub fn put(m: &V, session: Option<&Connection>) -> Result<V> {
    let path = config::config_dir().join("kwinrc");
    let before = fs::read_to_string(&path).unwrap_or_default();
    let worn = |group: &str, key: &str| {
        let group = format!("[{group}]");
        let mut inside = false;
        before.lines().find_map(|l| {
            if l.starts_with('[') {
                inside = l.trim() == group;
                return None;
            }
            l.split_once('=')
                .filter(|(k, _)| inside && k.trim() == key)
                .map(|(_, v)| v.trim().to_string())
        })
    };
    const BLUR: &str = "Effect-blur";
    let mine = m["glass"].is_object() || worn("Nakar", "Glass").is_some();
    let changes: Vec<_> = keys(m)
        .into_iter()
        .map(|(k, v)| ("Nakar", k, v))
        .chain(
            glass(m)
                .into_iter()
                .filter(|_| mine)
                .map(|(k, v)| (BLUR, k, v)),
        )
        .filter(|(g, k, v)| worn(g, k) != *v)
        .collect();
    if !changes.is_empty() {
        config::ini_patch(&path, &changes)?;
        if let Some(bus) = session
            && let Ok(p) = Proxy::new(bus, "org.kde.KWin", "/KWin", "org.kde.KWin")
        {
            let _ = p.call::<_, _, ()>("reconfigure", &());
            for (_, effect) in [
                (changes.iter().any(|c| c.0 == BLUR), "blur"),
                (changes.iter().any(|c| c.1 == "Light"), "nakarlight"),
            ]
            .iter()
            .filter(|e| e.0)
            {
                if let Ok(p) = Proxy::new(bus, "org.kde.KWin", "/Effects", "org.kde.kwin.Effects") {
                    let _ = p.call::<_, _, ()>("reconfigureEffect", &(effect));
                }
            }
        }
    }
    Ok(json!({"ok": true, "changes": changes.len()}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_valid_gets_through() {
        let v = |m: V, k: &str| {
            keys(&m)
                .into_iter()
                .find(|(c, _)| *c == k)
                .and_then(|(_, v)| v)
        };
        assert_eq!(v(json!({"radius": 12}), "Radius").as_deref(), Some("12"));
        assert_eq!(
            v(json!({"radius": [0, 18, 0, 18.5]}), "Radius").as_deref(),
            Some("0,18,0,18.5")
        );
        assert_eq!(v(json!({"radius": 900}), "Radius").as_deref(), Some("40"));
        assert_eq!(v(json!({"radius": [1, 2]}), "Radius"), None);
        assert_eq!(
            v(json!({"border": {"color": "#ff4655"}}), "EdgeColor").as_deref(),
            Some("#ff4655")
        );
        assert_eq!(
            v(json!({"border": {"color": "network\n[Otro]"}}), "EdgeColor"),
            None
        );
        assert_eq!(v(json!({}), "Height"), None);
        assert_eq!(
            v(json!({"title": {"color": "#0f1923"}}), "BarColor").as_deref(),
            Some("#0f1923")
        );
        assert_eq!(v(json!({"title": {"text": "white"}}), "BarText"), None);
        assert_eq!(v(json!({"border": {"color": "#ff4655"}}), "Light"), None);
        let l = v(json!({"border": {"width": 2, "color": ["#4a2078", "#a466ff"], "turn": 8.5}, "glow": {"range": 900, "colors": ["#5a1ea8aa", "red"]},
            "current": {"color": "#ff4655", "count": 90}, "corners": {"color": "white"}}), "Light").unwrap();
        let l: V = serde_json::from_str(&l).unwrap();
        assert_eq!(l["around"], json!(["#5a1ea8aa"]));
        assert_eq!(
            (l["range"].as_f64(), l["turn"].as_f64()),
            (Some(50.0), Some(8.5))
        );
        assert_eq!(l["current"]["count"].as_f64(), Some(4.0));
        assert_eq!(l["current"]["hot"], "#ff4655");
        assert!(l["corners"].is_null());
        assert_eq!(
            v(
                json!({"border": {"color": ["#4a2078", "#a466ff"]}}),
                "EdgeColor"
            )
            .as_deref(),
            Some("#4a2078")
        );
        assert_eq!(v(json!({}), "Glass"), None);
        let g = glass(&json!({"glass": {"blur": 40, "saturation": 90}}));
        assert_eq!(g[0].1.as_deref(), Some("15"));
        assert_eq!(g[1].1, None);
        assert_eq!(g[2].1.as_deref(), Some("90"));
    }
}
